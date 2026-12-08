//! Destination slugs listed in `_allowed-broken-links.txt` (in the content root), whose
//! `broken-link` and `templ-broken-link` flaws are suppressed in all locales.
//!
//! One slug per line; `#` comments and blank lines separate rationale groups. Entries match
//! the link target after redirects, ignoring locale, `/docs/`, case, query, and fragment.

use std::collections::HashSet;
use std::fs;
use std::sync::LazyLock;

use rari_types::globals::{cache_content, content_root};

use crate::resolve::{strip_locale_from_url, url_to_folder_path};

const FILE_NAME: &str = "_allowed-broken-links.txt";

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
    use super::{is_listed, normalize_slug, parse_allowed};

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
}
