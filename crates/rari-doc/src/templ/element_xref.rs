//! Lazy index of en-US HTML, SVG, and MathML element page slugs.
//!
//! Used by the `htmlelement`, `svgelement`, and `mathmlelement` templates to
//! resolve an element name to its canonical slug instead of hard-coding the
//! `Web/<Family>/Reference/Element(s)/<name>` path, so links follow content
//! reorganizations. Slugs are locale-invariant, so walking the en-US tree is
//! enough and the result is reused for every locale.
//!
//! Each page is indexed under its path relative to the family root, which
//! includes attribute pages such as `input/checkbox`. Element pages nested
//! below the root are also indexed under their leaf segment, so a future
//! grouping such as `Elements/forms/select` stays reachable as
//! `{{HTMLElement("select")}}`. A leaf shared by several pages is marked
//! ambiguous and only resolves via its full path.
//!
//! Keys are lowercased: content writes names like `Form` or `textarea` for
//! `textArea`, and element folders are lowercase on disk, so slugs within a
//! family never differ by case alone.

use std::collections::HashMap;
use std::path::PathBuf;

use rari_types::fm_types::PageType;
use rari_types::globals::content_root;
use rari_types::locale::Locale;

use super::ReferenceIndex;
use crate::error::DocError;
use crate::helpers::subpages::{SubPagesSorter, get_sub_pages_skipping_errors};
use crate::pages::page::PageLike;
use crate::resolve::url_to_folder_path;
use crate::templ::api::RariApi;

#[derive(Clone, Copy, Debug)]
pub(crate) enum ElementFamily {
    Html,
    Svg,
    Mathml,
}

impl ElementFamily {
    fn page_type(self) -> PageType {
        match self {
            Self::Html => PageType::HtmlElement,
            Self::Svg => PageType::SvgElement,
            Self::Mathml => PageType::MathmlElement,
        }
    }

    fn slug_prefix(self) -> &'static str {
        match self {
            Self::Html => "Web/HTML/Reference/Elements/",
            Self::Svg => "Web/SVG/Reference/Element/",
            Self::Mathml => "Web/MathML/Reference/Element/",
        }
    }
}

#[derive(Default)]
struct FamilyIndex {
    /// Lowercased sub path below the family root to canonical slug.
    paths: HashMap<String, String>,
    /// Lowercased leaf segment of nested element pages to canonical slug, or
    /// `None` when ambiguous.
    leaves: HashMap<String, Option<String>>,
}

struct ElementIndex {
    html: FamilyIndex,
    svg: FamilyIndex,
    mathml: FamilyIndex,
}

impl ElementIndex {
    fn family(&self, family: ElementFamily) -> &FamilyIndex {
        match family {
            ElementFamily::Html => &self.html,
            ElementFamily::Svg => &self.svg,
            ElementFamily::Mathml => &self.mathml,
        }
    }
}

static ELEMENT_INDEX: ReferenceIndex<ElementIndex> = ReferenceIndex::new();

/// Never fails, so that unresolved names still fall back to the default slug.
fn build_index() -> Result<(ElementIndex, Vec<PathBuf>), DocError> {
    let mut skipped = Vec::new();
    let index = ElementIndex {
        html: build_family_index(ElementFamily::Html, &mut skipped),
        svg: build_family_index(ElementFamily::Svg, &mut skipped),
        mathml: build_family_index(ElementFamily::Mathml, &mut skipped),
    };
    Ok((index, skipped))
}

/// Adds the paths of the pages that could not be read to `skipped`: pages
/// below the family root, or the root itself.
fn build_family_index(family: ElementFamily, skipped: &mut Vec<PathBuf>) -> FamilyIndex {
    let root_slug = family.slug_prefix().trim_end_matches('/');
    let root = format!("/en-US/docs/{root_slug}");
    let pages = match get_sub_pages_skipping_errors(&root, None, SubPagesSorter::Slug) {
        Ok((pages, skipped_pages)) => {
            skipped.extend(skipped_pages);
            pages
        }
        Err(e) => {
            tracing::error!(
                parent: None,
                "failed to build {family:?} element index from {root}: {e}"
            );
            skipped.push(
                content_root()
                    .join(Locale::EnUs.as_folder_str())
                    .join(url_to_folder_path(root_slug))
                    .join("index.md"),
            );
            return FamilyIndex::default();
        }
    };
    let mut index = FamilyIndex::default();
    for page in pages {
        let Some(sub_slug) = page.slug().strip_prefix(family.slug_prefix()) else {
            continue;
        };
        let is_element = page.page_type() == family.page_type();
        index_one(&mut index, sub_slug, page.slug(), is_element);
    }
    if index.paths.is_empty() {
        // E.g. the root redirects elsewhere, so no slug has the expected prefix.
        tracing::warn!(
            parent: None,
            "{family:?} element index is empty: no pages below {root} with slug prefix {}",
            family.slug_prefix()
        );
    }
    index
}

fn index_one(index: &mut FamilyIndex, sub_slug: &str, canonical_slug: &str, is_element: bool) {
    if sub_slug.is_empty() {
        return;
    }
    let key = sub_slug.to_lowercase();
    if is_element && let Some((_, leaf)) = key.rsplit_once('/') {
        insert_leaf(index, leaf, canonical_slug);
    }
    index.paths.insert(key, canonical_slug.to_string());
}

fn insert_leaf(index: &mut FamilyIndex, name: &str, slug: &str) {
    let entry = index
        .leaves
        .entry(name.to_string())
        .or_insert_with(|| Some(slug.to_string()));
    if entry.as_deref().is_some_and(|existing| existing != slug) {
        *entry = None;
    }
}

fn resolve_element_slug(family: ElementFamily, name: &str) -> Option<String> {
    let index = ELEMENT_INDEX.get_or_build(build_index).ok()?;
    resolve_from_index(index.family(family), name).map(str::to_string)
}

fn resolve_from_index<'a>(index: &'a FamilyIndex, name: &str) -> Option<&'a str> {
    let key = name.to_lowercase();
    index
        .paths
        .get(&key)
        .or_else(|| index.leaves.get(&key).and_then(Option::as_ref))
        .map(String::as_str)
}

/// Split `button#formaction` into the element name and its fragment, so the
/// name still resolves through the index.
fn split_inline_anchor(element_name: &str) -> (&str, Option<&str>) {
    match element_name.split_once('#') {
        Some((name, fragment)) => (name, Some(fragment)),
        None => (element_name, None),
    }
}

pub(crate) fn link_element(
    family: ElementFamily,
    element_name: &str,
    display: &str,
    code: bool,
    title: Option<&str>,
    anchor: Option<&str>,
    locale: Locale,
) -> Result<String, DocError> {
    let (element_name, inline_anchor) = split_inline_anchor(element_name);
    let fallback_slug = format!("{}{element_name}", family.slug_prefix());
    let slug = resolve_element_slug(family, element_name).unwrap_or(fallback_slug);
    let mut url = format!("/{}/docs/{slug}", locale.as_url_str());
    if let Some(anchor) = anchor.or(inline_anchor) {
        if !anchor.starts_with('#') {
            url.push('#');
        }
        url.push_str(anchor);
    }

    RariApi::link(&url, Some(locale), Some(display), code, title, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PREFIX: &str = "Web/HTML/Reference/Elements/";

    fn fixture() -> FamilyIndex {
        let mut index = FamilyIndex::default();
        for sub_slug in [
            "a",
            "Heading_Elements",
            "input",
            "forms/input",
            "forms/select",
            "media/track",
            "table/track",
        ] {
            index_one(&mut index, sub_slug, &format!("{PREFIX}{sub_slug}"), true);
        }
        // Attribute pages are not elements.
        for sub_slug in ["input/checkbox", "meta/name/viewport"] {
            index_one(&mut index, sub_slug, &format!("{PREFIX}{sub_slug}"), false);
        }
        index
    }

    #[test]
    fn resolve_cases() {
        struct Case {
            name: &'static str,
            input: &'static str,
            expected: Option<&'static str>,
        }
        let cases = vec![
            Case {
                name: "flat page resolves by sub slug",
                input: "a",
                expected: Some("Web/HTML/Reference/Elements/a"),
            },
            Case {
                name: "nested page resolves by full sub path",
                input: "forms/select",
                expected: Some("Web/HTML/Reference/Elements/forms/select"),
            },
            Case {
                name: "nested page resolves by unique leaf",
                input: "select",
                expected: Some("Web/HTML/Reference/Elements/forms/select"),
            },
            Case {
                name: "ambiguous leaf does not resolve",
                input: "track",
                expected: None,
            },
            Case {
                name: "exact path beats nested leaf alias",
                input: "input",
                expected: Some("Web/HTML/Reference/Elements/input"),
            },
            Case {
                name: "lookup is case insensitive",
                input: "heading_elements",
                expected: Some("Web/HTML/Reference/Elements/Heading_Elements"),
            },
            Case {
                name: "nested leaf alias is case insensitive",
                input: "Select",
                expected: Some("Web/HTML/Reference/Elements/forms/select"),
            },
            Case {
                name: "attribute page resolves by full sub path",
                input: "input/checkbox",
                expected: Some("Web/HTML/Reference/Elements/input/checkbox"),
            },
            Case {
                name: "attribute page does not resolve by leaf",
                input: "checkbox",
                expected: None,
            },
            Case {
                name: "unknown name does not resolve",
                input: "blink",
                expected: None,
            },
        ];

        let index = fixture();
        for case in cases {
            assert_eq!(
                resolve_from_index(&index, case.input),
                case.expected,
                "{}",
                case.name
            );
        }
    }

    #[test]
    fn split_inline_anchor_cases() {
        struct Case {
            name: &'static str,
            input: &'static str,
            expected: (&'static str, Option<&'static str>),
        }
        let cases = vec![
            Case {
                name: "plain name has no anchor",
                input: "button",
                expected: ("button", None),
            },
            Case {
                name: "fragment is split off",
                input: "button#formaction",
                expected: ("button", Some("formaction")),
            },
            Case {
                name: "nested path keeps its fragment",
                input: "forms/select#attributes",
                expected: ("forms/select", Some("attributes")),
            },
        ];

        for case in cases {
            assert_eq!(
                split_inline_anchor(case.input),
                case.expected,
                "{}",
                case.name
            );
        }
    }

    /// The test content root has no MathML pages.
    #[test]
    fn missing_family_root_yields_empty_index_and_is_skipped() {
        let mut skipped = Vec::new();
        let index = build_family_index(ElementFamily::Mathml, &mut skipped);
        assert_eq!(
            skipped,
            [content_root().join("en-us/web/mathml/reference/element/index.md")]
        );
        assert!(index.paths.is_empty());
        assert!(index.leaves.is_empty());
    }

    #[test]
    fn empty_sub_slug_is_skipped() {
        let mut index = FamilyIndex::default();
        index_one(&mut index, "", "Web/HTML/Reference/Elements", true);
        assert!(index.paths.is_empty());
        assert!(index.leaves.is_empty());
    }
}
