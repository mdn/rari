use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;

use memoize::memoize;
use rari_types::fm_types::PageType;
use rari_types::globals::{cache_content, deny_warnings};
use rari_types::locale::Locale;

use super::l10n::l10n_json_data;
use super::titles::api_page_title;
use crate::error::DocError;
use crate::html::links::{LinkModifier, render_internal_link};
use crate::pages::page::{Page, PageLike, PageReader};
use crate::redirects::resolve_redirect;
use crate::utils::COLLATOR;
use crate::walker::walk_builder;

fn title_sorter(a: &Page, b: &Page) -> Ordering {
    COLLATOR.with(|c| c.compare(a.title(), b.title()))
}

fn short_title_sorter(a: &Page, b: &Page) -> Ordering {
    COLLATOR.with(|c| c.compare(a.short_title_or_title(), b.short_title_or_title()))
}

fn title_api_sorter(a: &Page, b: &Page) -> Ordering {
    COLLATOR.with(|c| c.compare(api_page_title(a), api_page_title(b)))
}

fn slug_sorter(a: &Page, b: &Page) -> Ordering {
    COLLATOR.with(|c| c.compare(a.slug(), b.slug()))
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SubPagesSorter {
    #[default]
    Title,
    ShortTitle,
    Slug,
    TitleAPI,
}

impl SubPagesSorter {
    pub fn sorter(&self) -> fn(a: &Page, b: &Page) -> Ordering {
        match self {
            SubPagesSorter::Title => title_sorter,
            SubPagesSorter::ShortTitle => short_title_sorter,
            SubPagesSorter::Slug => slug_sorter,
            SubPagesSorter::TitleAPI => title_api_sorter,
        }
    }
}

pub fn write_li_with_badges(
    out: &mut String,
    page: &Page,
    locale: Locale,
    code: bool,
    closed: bool,
) -> Result<(), DocError> {
    let locale_page = if locale != Default::default() {
        &Page::from_url_with_locale_and_fallback(page.url(), locale)?
    } else {
        page
    };
    out.push_str("<li>");
    render_internal_link(
        out,
        locale_page.url(),
        None,
        &html_escape::encode_safe(locale_page.short_title_or_title()),
        None,
        &LinkModifier {
            code,
            only_en_us: locale_page.locale() != locale,
            ..LinkModifier::with_badges(page, locale)
        },
        true,
    )?;
    if closed {
        write!(out, "</li>")?;
    }
    Ok(())
}

pub fn write_li_with_details(
    out: &mut String,
    page: &Page,
    locale: Locale,
    code: bool,
    inner: &str,
) -> Result<(), DocError> {
    let locale_page = if locale != Default::default() {
        &Page::from_url_with_locale_and_fallback(page.url(), locale)?
    } else {
        page
    };
    out.push_str("<li><details><summary>");
    render_internal_link(
        out,
        locale_page.url(),
        None,
        &html_escape::encode_safe(locale_page.short_title_or_title()),
        None,
        &LinkModifier {
            code,
            only_en_us: locale_page.locale() != locale,
            ..LinkModifier::with_badges(page, locale)
        },
        true,
    )?;
    out.push_str("</summary><ol>");
    out.push_str(inner);
    out.push_str("</ol></details></li>");
    Ok(())
}

pub fn write_parent_li(out: &mut String, page: &Page, locale: Locale) -> Result<(), DocError> {
    let content = l10n_json_data("Template", "overview", locale)?;
    out.push_str("<li>");
    render_internal_link(
        out,
        page.url(),
        None,
        content,
        None,
        &LinkModifier {
            only_en_us: page.locale() != locale,
            ..LinkModifier::with_badges(page, locale)
        },
        true,
    )?;
    out.push_str("</li>");
    Ok(())
}

pub fn list_sub_pages_reverse_internal(
    out: &mut String,
    url: &str,
    locale: Locale,
    sorter: Option<SubPagesSorter>,
    page_types: &[PageType],
    code: bool,
) -> Result<(), DocError> {
    let sub_pages = get_sub_pages(url, Some(1), sorter.unwrap_or_default())?;

    for sub_page in sub_pages.iter().rev() {
        if !page_types.is_empty() && !page_types.contains(&sub_page.page_type()) {
            continue;
        }
        write_li_with_badges(out, sub_page, locale, code, true)?;
    }
    Ok(())
}

pub struct ListSubPagesContext<'a> {
    pub sorter: Option<SubPagesSorter>,
    pub page_types: &'a [PageType],
    pub code: bool,
    pub include_parent: bool,
}

pub fn list_sub_pages_flattened_internal(
    out: &mut String,
    url: &str,
    locale: Locale,
    depth: Option<usize>,
    ListSubPagesContext {
        sorter,
        page_types,
        code,
        include_parent,
    }: ListSubPagesContext<'_>,
) -> Result<(), DocError> {
    let sub_pages = get_sub_pages(url, depth, sorter.unwrap_or_default())?;
    if include_parent {
        let page = Page::from_url_with_locale_and_fallback(url, locale)?;
        write_parent_li(out, &page, locale)?;
    }
    for sub_page in sub_pages {
        if !page_types.is_empty() && !page_types.contains(&sub_page.page_type()) {
            continue;
        }
        write_li_with_badges(out, &sub_page, locale, code, true)?;
    }
    Ok(())
}
pub fn list_sub_pages_nested_internal(
    out: &mut String,
    url: &str,
    locale: Locale,
    depth: Option<usize>,
    ListSubPagesContext {
        sorter,
        page_types,
        code,
        include_parent,
    }: ListSubPagesContext<'_>,
) -> Result<(), DocError> {
    if depth == Some(0) {
        return Ok(());
    }
    let sub_pages = get_sub_pages(url, Some(1), sorter.unwrap_or_default())?;
    let depth = depth.map(|i| i.saturating_sub(1));
    if include_parent {
        let page = Page::from_url_with_locale_and_fallback(url, locale)?;
        write_parent_li(out, &page, locale)?;
    }
    for sub_page in sub_pages {
        let page_type_match = page_types.is_empty() || page_types.contains(&sub_page.page_type());
        let sub_sub_pages = get_sub_pages(sub_page.url(), depth, sorter.unwrap_or_default())?;
        if sub_sub_pages.is_empty() {
            if page_type_match {
                write_li_with_badges(out, &sub_page, locale, code, true)?;
            }
        } else {
            let mut sub_pages_out = String::new();
            list_sub_pages_nested_internal(
                &mut sub_pages_out,
                sub_page.url(),
                locale,
                depth,
                ListSubPagesContext {
                    sorter,
                    page_types,
                    code,
                    include_parent,
                },
            )?;
            if page_type_match {
                if sub_pages_out.is_empty() {
                    write_li_with_badges(out, &sub_page, locale, code, true)?;
                } else {
                    write_li_with_details(out, &sub_page, locale, code, &sub_pages_out)?;
                }
            }
        }
    }
    Ok(())
}

pub fn list_sub_pages_flattened_grouped_internal(
    out: &mut String,
    url: &str,
    locale: Locale,
    depth: Option<usize>,
    ListSubPagesContext {
        sorter,
        page_types,
        code,
        include_parent,
    }: ListSubPagesContext<'_>,
) -> Result<(), DocError> {
    let sub_pages = get_sub_pages(url, depth, sorter.unwrap_or_default())?;

    let mut grouped = BTreeMap::new();
    for sub_page in sub_pages.iter() {
        if !page_types.is_empty() && !page_types.contains(&sub_page.page_type()) {
            continue;
        }
        let title = sub_page.title();
        let prefix_index = if !title.is_empty() {
            title
                .chars()
                .enumerate()
                .skip_while(|(_, c)| matches!(c, ':' | '-'))
                .find(|(_, c)| *c == '-')
                .map(|(i, _)| i)
        } else {
            None
        };
        if let Some(prefix) = prefix_index.map(|i| &title[..i]) {
            grouped
                .entry(prefix)
                .and_modify(|l: &mut Vec<_>| l.push(sub_page))
                .or_insert(vec![sub_page]);
        } else {
            grouped.insert(sub_page.title(), vec![sub_page]);
        }
    }
    if include_parent {
        let page = Page::from_url_with_locale_and_fallback(url, locale)?;
        write_parent_li(out, &page, locale)?;
    }
    for (prefix, group) in grouped {
        let keep_group = group.len() > 2;
        if keep_group {
            out.extend([
                "<li><details><summary><span>",
                &html_escape::encode_safe(prefix),
                "-*</span></summary><ol>",
            ]);
        }
        for sub_page in group {
            write_li_with_badges(out, sub_page, locale, code, true)?;
        }
        if keep_group {
            out.push_str("</ol></details></li>");
        }
    }
    Ok(())
}

pub fn get_sub_pages(
    url: &str,
    depth: Option<usize>,
    sorter: SubPagesSorter,
) -> Result<Vec<Page>, DocError> {
    let (paths, locale) = sub_page_paths(url, depth)?;
    let mut sub_pages = paths
        .into_iter()
        .map(|p| Page::read(p, Some(locale)))
        .collect::<Result<Vec<_>, DocError>>()?;
    sub_pages.sort_by(sorter.sorter());
    Ok(sub_pages)
}

/// Like [`get_sub_pages`], but skips (and logs) sub pages that fail to read,
/// so one broken page doesn't prevent building an index over the rest.
/// Also returns the paths of the skipped pages.
///
/// Skips are logged without a parent span, so they aren't reported as flaws
/// of whichever page triggered the index build.
pub(crate) fn get_sub_pages_skipping_errors(
    url: &str,
    depth: Option<usize>,
    sorter: SubPagesSorter,
) -> Result<(Vec<Page>, Vec<PathBuf>), DocError> {
    let (paths, locale) = sub_page_paths(url, depth)?;
    let mut sub_pages = Vec::with_capacity(paths.len());
    let mut skipped = Vec::new();
    for path in paths {
        match Page::read(&path, Some(locale)) {
            Ok(page) => sub_pages.push(page),
            Err(e) => {
                tracing::error!(parent: None, "skipping unreadable page {}: {e}", path.display());
                skipped.push(path);
            }
        }
    }
    sub_pages.sort_by(sorter.sorter());
    Ok((sub_pages, skipped))
}

/// Paths of the pages below `url` (excluding the page itself) and its locale.
fn sub_page_paths(url: &str, depth: Option<usize>) -> Result<(Vec<PathBuf>, Locale), DocError> {
    let redirect = resolve_redirect(url);
    let url = match redirect.as_ref() {
        Some(redirect) if deny_warnings() => {
            return Err(DocError::RedirectedLink {
                from: url.to_string(),
                to: redirect.to_string(),
            });
        }
        Some(redirect) => redirect,
        None => url,
    };
    let doc = Page::from_url_with_fallback(url)?;
    let full_path = doc.full_path();
    let mut paths = match full_path.parent() {
        Some(folder) => read_sub_folders(folder.to_path_buf(), depth)?,
        None => vec![],
    };
    paths.retain(|p| p.as_path() != full_path);
    Ok((paths, doc.locale()))
}

fn read_sub_folders(folder: PathBuf, depth: Option<usize>) -> Result<Vec<PathBuf>, ignore::Error> {
    if cache_content() {
        read_sub_folders_internal(folder, depth)
    } else {
        memoized_original_read_sub_folders_internal(folder, depth)
    }
}

#[memoize(SharedCache)]
#[allow(non_snake_case)]
fn read_sub_folders_internal(
    folder: PathBuf,
    depth: Option<usize>,
) -> Result<Vec<PathBuf>, ignore::Error> {
    Ok(walk_builder(&[folder], None)?
        .max_depth(depth.map(|i| i + 1))
        .build()
        .filter_map(|f| f.ok())
        .filter(|f| f.file_type().map(|ft| ft.is_file()).unwrap_or(false))
        .map(|f| f.into_path())
        .collect())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use rari_types::globals::content_root;

    use super::*;

    /// Doc tree in the test content root, removed on drop.
    struct Fixture {
        root: PathBuf,
        /// Topmost folder that didn't exist before.
        created: PathBuf,
    }

    impl Fixture {
        fn new(folder: &str, files: &[(&str, &str)]) -> Self {
            let root = content_root().join("en-us").join(folder);
            let created = root
                .ancestors()
                .take_while(|path| !path.exists())
                .last()
                .unwrap_or(&root)
                .to_path_buf();
            for (rel, frontmatter) in files {
                let path = root.join(rel).join("index.md");
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, format!("---\n{frontmatter}\n---\n")).unwrap();
            }
            Self { root, created }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.created);
        }
    }

    #[test]
    fn unreadable_sub_page_fails_or_is_skipped() {
        let fixture = Fixture::new(
            "web/sub_pages_test",
            &[
                ("", "title: Root\nslug: Web/Sub_pages_test"),
                ("good", "title: Good\nslug: Web/Sub_pages_test/Good"),
                ("broken", ": [broken"),
            ],
        );
        let url = "/en-US/docs/Web/Sub_pages_test";

        assert!(get_sub_pages(url, None, SubPagesSorter::Slug).is_err());

        let (pages, skipped) =
            get_sub_pages_skipping_errors(url, None, SubPagesSorter::Slug).unwrap();
        assert_eq!(skipped, [fixture.root.join("broken/index.md")]);
        let slugs: Vec<_> = pages.iter().map(|page| page.slug()).collect();
        assert_eq!(slugs, ["Web/Sub_pages_test/Good"]);
    }
}
