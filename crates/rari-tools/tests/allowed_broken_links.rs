//! Runs in its own test binary, since it installs the global `IN_MEMORY` subscriber.

use std::fs;
use std::path::PathBuf;

use indoc::formatdoc;
use rari_doc::allowed_broken_links::prune_file;
use rari_doc::issues::{DIssue, IN_MEMORY, IssueType};
use rari_doc::pages::page::{Page, PageBuilder, PageLike};
use rari_types::globals::content_root;
use rari_types::locale::Locale;
use serial_test::file_serial;
use tracing_subscriber::layer::SubscriberExt;

/// An en-US page and `_allowed-broken-links.txt` in the test content root, removed on drop.
struct Fixture {
    paths: Vec<PathBuf>,
}

impl Fixture {
    fn new(slug: &str, body: &str, allowed: &str) -> Self {
        let dir = content_root()
            .join(Locale::EnUs.as_folder_str())
            .join(slug.to_lowercase());
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("index.md"),
            formatdoc! {"
                ---
                title: Source
                slug: {slug}
                ---

                {body}
            "},
        )
        .unwrap();
        let allowed_path = content_root().join("_allowed-broken-links.txt");
        fs::write(&allowed_path, allowed).unwrap();
        Self {
            paths: vec![dir, allowed_path],
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for path in &self.paths {
            if path.is_dir() {
                fs::remove_dir_all(path).ok();
            } else {
                fs::remove_file(path).ok();
            }
        }
    }
}

#[test]
#[file_serial(file_fixtures)]
fn suppresses_and_keeps_only_referenced_entries() {
    let _fixture = Fixture::new(
        "AllowedSource",
        r#"[a](/en-US/docs/Web/API/Listed) [b](/en-US/docs/Web/API/Unlisted) {{Next("Web/API/ListedNav")}}"#,
        "# Rationale\nWeb/API/Listed\nWeb/API/ListedNav\nWeb/API/Unused\n",
    );
    tracing::subscriber::set_global_default(tracing_subscriber::registry().with(IN_MEMORY.clone()))
        .unwrap();

    let page = Page::from_url("/en-US/docs/AllowedSource").unwrap();
    page.build().unwrap();
    let (_, issues) = IN_MEMORY
        .get_events()
        .remove(page.full_path().to_string_lossy().as_ref())
        .unwrap_or_default();
    let broken = issues
        .into_iter()
        .filter_map(|issue| DIssue::from_issue(issue, &page))
        .filter(|issue| {
            matches!(
                issue.display_issue().name,
                IssueType::BrokenLink | IssueType::TemplBrokenLink
            )
        })
        .map(|issue| issue.display_issue().explanation.clone())
        .collect::<Vec<_>>();
    assert_eq!(
        broken,
        vec![Some(
            "Link /en-US/docs/Web/API/Unlisted doesn't resolve. If the link is intentional, \
             add its target slug to _allowed-broken-links.txt"
                .to_string()
        )]
    );

    assert_eq!(prune_file().unwrap(), 1);
    assert_eq!(
        fs::read_to_string(content_root().join("_allowed-broken-links.txt")).unwrap(),
        "# Rationale\nWeb/API/Listed\nWeb/API/ListedNav\n"
    );
}
