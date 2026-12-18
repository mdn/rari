//! Destination slugs listed in `_allowed-broken-links.txt` (in the content root), whose
//! `broken-link` and `templ-broken-link` flaws are suppressed in all locales.
//!
//! One slug per line; `#` comments and blank lines separate rationale groups. Entries match
//! the link target after redirects, ignoring locale, `/docs/`, case, query, and fragment.

use std::cell::Cell;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::{LazyLock, Mutex};

use rari_types::globals::{cache_content, content_root};

use crate::pages::page::PageLike;
use crate::resolve::{strip_locale_from_url, url_to_folder_path};

const FILE_NAME: &str = "_allowed-broken-links.txt";

/// Appended to broken link flaws on content pages.
pub(crate) const HINT: &str =
    ". If the link is intentional, add its target slug to _allowed-broken-links.txt";

static ALLOWED: LazyLock<HashSet<String>> = LazyLock::new(read_allowed);

fn read_allowed() -> HashSet<String> {
    let path = content_root().join(FILE_NAME);
    match fs::read_to_string(&path) {
        Ok(contents) => parse_allowed(&contents),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => HashSet::new(),
        Err(error) => {
            tracing::warn!("Unable to read {}: {error}", path.display());
            HashSet::new()
        }
    }
}

static REFERENCED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

/// Returns whether a broken link to `url` is listed and should not be reported.
pub fn is_allowed(url: &str) -> bool {
    if cache_content() {
        is_listed(&ALLOWED, url)
    } else {
        // `serve` without `--cache` must reflect edits to the file.
        is_listed(&read_allowed(), url)
    }
}

fn is_listed(allowed: &HashSet<String>, url: &str) -> bool {
    normalize_slug(url).is_some_and(|slug| allowed.contains(&slug))
}

/// Marks an entry as still needed, so that `prune_file` keeps it.
pub fn record_reference(url: &str) {
    if let Some(slug) = normalize_slug(url) {
        REFERENCED
            .lock()
            .expect("allowed broken link reference lock poisoned")
            .insert(slug);
    }
}

thread_local! {
    static RENDERING_CONTENT_PAGE: Cell<bool> = const { Cell::new(false) };
}

/// Runs `render` with macro lookups attributed to `page`, see `record_macro_reference`.
pub(crate) fn render_for_page<T>(page: &impl PageLike, render: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            RENDERING_CONTENT_PAGE.set(self.0);
        }
    }
    let _restore = Restore(RENDERING_CONTENT_PAGE.replace(is_in_content(page)));
    render()
}

/// Returns whether `page` is in content, whose references keep entries from being pruned.
pub(crate) fn is_in_content(page: &impl PageLike) -> bool {
    page.full_path().starts_with(content_root())
}

/// Like `record_reference`, for macros that look up a page without emitting a link to it.
pub(crate) fn record_macro_reference(url: &str) {
    if RENDERING_CONTENT_PAGE.get() {
        record_reference(url);
    }
}

fn prune_unneeded(contents: &str, still_unresolved: &HashSet<String>) -> (String, usize) {
    #[derive(Default)]
    struct Section<'a> {
        /// Each line with its parsed entry, if any.
        lines: Vec<(&'a str, Option<String>)>,
        separator: String,
    }

    let mut leading_blanks = String::new();
    let mut sections: Vec<Section> = Vec::new();
    let mut current = Section::default();
    for line in contents.split_inclusive('\n') {
        if line.trim().is_empty() {
            if current.lines.is_empty() {
                if let Some(previous) = sections.last_mut() {
                    previous.separator.push_str(line);
                } else {
                    leading_blanks.push_str(line);
                }
            } else {
                current.separator.push_str(line);
                sections.push(std::mem::take(&mut current));
            }
        } else {
            current.lines.push((line, parse_entry(line)));
        }
    }
    if !current.lines.is_empty() {
        sections.push(current);
    }

    let mut kept = Vec::new();
    let mut removed = 0;
    for (index, section) in sections.iter().enumerate() {
        let (mut entries, mut surviving_entries) = (0, 0);
        for slug in section.lines.iter().filter_map(|(_, entry)| entry.as_ref()) {
            entries += 1;
            if still_unresolved.contains(slug) {
                surviving_entries += 1;
            }
        }
        removed += entries - surviving_entries;
        if entries == 0 || surviving_entries > 0 {
            kept.push(index);
        }
    }

    let mut output = leading_blanks;
    for (kept_position, index) in kept.iter().copied().enumerate() {
        if let Some(previous_index) = kept_position.checked_sub(1).map(|i| kept[i]) {
            if index == previous_index + 1 {
                output.push_str(&sections[previous_index].separator);
            } else {
                output.push('\n');
            }
        }
        let lines = &sections[index].lines;
        let mut seen_entry = false;
        let mut keep_comments = true;
        for (position, (line, entry)) in lines.iter().enumerate() {
            match entry {
                Some(slug) => {
                    seen_entry = true;
                    if still_unresolved.contains(slug) {
                        output.push_str(line);
                    }
                }
                None => {
                    // A comment after an entry describes the entries below it, up to the next comment.
                    if seen_entry && lines[position - 1].1.is_some() {
                        let mut described = lines[position..]
                            .iter()
                            .skip_while(|(_, entry)| entry.is_none())
                            .map_while(|(_, entry)| entry.as_ref())
                            .peekable();
                        keep_comments = described.peek().is_none()
                            || described.any(|slug| still_unresolved.contains(slug));
                    }
                    if keep_comments {
                        output.push_str(line);
                    }
                }
            }
        }
    }
    if let Some(last_index) = kept.last()
        && *last_index == sections.len() - 1
    {
        output.push_str(&sections[*last_index].separator);
    }

    (output, removed)
}

/// Removes entries not recorded via `record_reference`, and returns how many were removed.
pub fn prune_file() -> std::io::Result<usize> {
    let path = content_root().join(FILE_NAME);
    prune_file_at(&path)
}

fn prune_file_at(path: &Path) -> std::io::Result<usize> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    let referenced = REFERENCED
        .lock()
        .expect("allowed broken link reference lock poisoned");
    let (pruned, removed) = prune_unneeded(&contents, &referenced);
    drop(referenced);
    if removed > 0 {
        fs::write(path, pruned)?;
    }
    Ok(removed)
}

fn parse_allowed(contents: &str) -> HashSet<String> {
    contents.lines().filter_map(parse_entry).collect()
}

fn parse_entry(line: &str) -> Option<String> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        None
    } else {
        normalize_slug(line)
    }
}

fn normalize_slug(value: &str) -> Option<String> {
    let value = value.split(['?', '#']).next().unwrap_or_default();
    let (_, value) = strip_locale_from_url(value);
    let value = value.strip_prefix('/').unwrap_or(value);
    let value = value.strip_prefix("docs/").unwrap_or(value);
    let value = value.trim_matches('/');
    (!value.is_empty()).then(|| url_to_folder_path(value).to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::{is_listed, normalize_slug, parse_allowed, prune_file_at, prune_unneeded};
    use std::collections::HashSet;

    #[test]
    fn parses_entries_ignoring_comments_and_blank_lines() {
        struct Case {
            name: &'static str,
            contents: &'static str,
            expected: &'static [&'static str],
        }
        let cases = [
            Case {
                name: "comments and blanks",
                contents: "# rationale\n\nWeb/API/Foo\n  # note\n Web/API/Bar \n",
                expected: &["web/api/foo", "web/api/bar"],
            },
            Case {
                name: "empty",
                contents: "\n # only a comment\n",
                expected: &[],
            },
        ];
        for case in cases {
            let actual = parse_allowed(case.contents);
            assert_eq!(
                actual,
                case.expected.iter().map(|s| s.to_string()).collect(),
                "{}",
                case.name
            );
        }
    }

    #[test]
    fn normalizes_locales_prefixes_queries_and_fragments() {
        struct Case {
            name: &'static str,
            url: &'static str,
            expected: Option<&'static str>,
        }
        let cases = [
            Case {
                name: "English URL",
                url: "/en-US/docs/Web/API/Foo?view=full#example",
                expected: Some("web/api/foo"),
            },
            Case {
                name: "translated URL",
                url: "/fr/docs/Web/API/Foo#example",
                expected: Some("web/api/foo"),
            },
            Case {
                name: "unlocalized path",
                url: "/docs/Web/API/Foo?x=1",
                expected: Some("web/api/foo"),
            },
            Case {
                name: "canonical case",
                url: "/de/docs/web/api/foo",
                expected: Some("web/api/foo"),
            },
            Case {
                name: "empty destination",
                url: "/fr/docs/#part",
                expected: None,
            },
        ];
        for case in cases {
            assert_eq!(
                normalize_slug(case.url).as_deref(),
                case.expected,
                "{}",
                case.name
            );
        }
    }

    #[test]
    fn only_listed_destinations_are_allowed() {
        let allowed = parse_allowed("Web/API/Listed\n");
        struct Case {
            name: &'static str,
            url: &'static str,
            expected: bool,
        }
        let cases = [
            Case {
                name: "listed target with fragment",
                url: "/en-US/docs/Web/API/Listed#part",
                expected: true,
            },
            Case {
                name: "listed target in another locale",
                url: "/fr/docs/Web/API/Listed",
                expected: true,
            },
            Case {
                name: "unlisted target",
                url: "/fr/docs/Web/API/Other",
                expected: false,
            },
            Case {
                name: "child of listed target",
                url: "/en-US/docs/Web/API/Listed/child",
                expected: false,
            },
        ];
        for case in cases {
            assert_eq!(
                is_listed(&allowed, case.url),
                case.expected,
                "{}",
                case.name
            );
        }
    }

    #[test]
    fn prunes_only_unused_entries_and_keeps_comments_and_spacing() {
        let contents = "# Group A rationale\nWeb/API/Keep\n\n# Group B rationale\nWeb/API/Remove\n";
        let remaining = HashSet::from(["web/api/keep".to_string()]);
        let (actual, removed) = prune_unneeded(contents, &remaining);
        assert_eq!(removed, 1);
        assert_eq!(actual, "# Group A rationale\nWeb/API/Keep\n");
    }

    #[test]
    fn keeps_rationale_for_surviving_entries_and_file_level_comments() {
        let contents = "# File note\n\n# Group rationale\nWeb/API/Keep\nWeb/API/Remove\n";
        let remaining = HashSet::from(["web/api/keep".to_string()]);
        let (actual, removed) = prune_unneeded(contents, &remaining);
        assert_eq!(removed, 1);
        assert_eq!(actual, "# File note\n\n# Group rationale\nWeb/API/Keep\n");
    }

    #[test]
    fn prunes_comments_within_a_group_only_with_all_entries_they_describe() {
        struct Case {
            name: &'static str,
            remaining: &'static [&'static str],
            expected: &'static str,
        }
        let contents =
            "# Group\nWeb/API/A\n# About B and C\nWeb/API/B\nWeb/API/C\n# Trailing note\n";
        let cases = [
            Case {
                name: "all described entries pruned",
                remaining: &["web/api/a"],
                expected: "# Group\nWeb/API/A\n# Trailing note\n",
            },
            Case {
                name: "one described entry survives",
                remaining: &["web/api/a", "web/api/c"],
                expected: "# Group\nWeb/API/A\n# About B and C\nWeb/API/C\n# Trailing note\n",
            },
            Case {
                name: "leading group comment stays",
                remaining: &["web/api/b"],
                expected: "# Group\n# About B and C\nWeb/API/B\n# Trailing note\n",
            },
        ];
        for case in cases {
            let remaining = case.remaining.iter().map(|s| s.to_string()).collect();
            let (actual, _) = prune_unneeded(contents, &remaining);
            assert_eq!(actual, case.expected, "{}", case.name);
        }
    }

    #[test]
    fn preserves_a_separated_file_header_when_all_groups_are_pruned() {
        let contents = "# Allowed broken links\n# Entries are reviewed exceptions.\n\n# Obsolete target rationale\nWeb/API/Removed\n";
        let (actual, removed) = prune_unneeded(contents, &HashSet::new());
        assert_eq!(removed, 1);
        assert_eq!(
            actual,
            "# Allowed broken links\n# Entries are reviewed exceptions.\n"
        );
    }

    #[test]
    fn references_from_multiple_locales_share_a_pruning_key() {
        let references = [
            "/en-US/docs/Web/API/Keep#anchor",
            "/fr/docs/Web/API/Keep?view=full",
        ]
        .into_iter()
        .filter_map(super::normalize_slug)
        .collect::<HashSet<_>>();
        let (actual, removed) = prune_unneeded("# Shared rationale\nWeb/API/Keep\n", &references);
        assert_eq!(removed, 0);
        assert_eq!(actual, "# Shared rationale\nWeb/API/Keep\n");
    }

    #[test]
    fn missing_file_is_empty_for_pruning() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("_allowed-broken-links.txt");
        assert_eq!(prune_file_at(&path).unwrap(), 0);
        assert!(!path.exists());
    }
}
