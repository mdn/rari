use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use rari_templ_func::rari_f;
use rari_types::bcd::BcdFeature;
use rari_types::fm_types::PageType;
use rari_types::globals::data_dir;
use rari_types::locale::Locale;

use crate::error::DocError;
use crate::helpers::subpages::{SubPagesSorter, get_sub_pages};
use crate::issues::get_issue_counter;
use crate::pages::json::CompatBreadcrumb;
use crate::pages::page::{Page, PageLike};

#[rari_f(register = "crate::Templ")]
pub fn compat() -> Result<String, DocError> {
    Ok(compat_internal(env.browser_compat))
}

#[rari_f(register = "crate::Templ")]
pub fn webextallcompattables() -> Result<String, DocError> {
    let mut out = String::new();
    let sub_pages = get_sub_pages(
        "/en-US/docs/Mozilla/Add-ons/WebExtensions/API",
        Some(1),
        SubPagesSorter::default(),
    )?;
    for page in sub_pages.iter().filter_map(|page| {
        if page.page_type() == PageType::WebextensionApi
            && let Page::Doc(doc) = page
        {
            return Some(doc);
        }
        None
    }) {
        for feature_name in &page.meta.browser_compat {
            out.extend([
                "<h2>",
                feature_name
                    .as_str()
                    .strip_prefix("webextensions.api.")
                    .unwrap_or(feature_name.as_str()),
                "</h2>",
            ]);
            out.push_str(&compat_internal(&[feature_name]));
        }
    }
    Ok(out)
}

static BCD_KEYS: LazyLock<Option<HashSet<String>>> = LazyLock::new(|| {
    let path = data_dir().join("@mdn/browser-compat-data/bcd_keys.json");
    let keys = std::fs::read_to_string(path)
        .map_err(DocError::from)
        .and_then(|data| Ok(serde_json::from_str(&data)?));
    match keys {
        Ok(keys) => Some(keys),
        Err(error) => {
            tracing::error!("Failed to load BCD keys: {error}");
            None
        }
    }
});

static BCD_FEATURES: LazyLock<HashMap<String, BcdFeature>> = LazyLock::new(|| {
    let path = data_dir().join("@mdn/browser-compat-data/bcd_features.json");
    std::fs::read_to_string(path)
        .map_err(DocError::from)
        .and_then(|data| Ok(serde_json::from_str(&data)?))
        .unwrap_or_else(|error| {
            tracing::error!("Failed to load BCD features: {error}");
            HashMap::new()
        })
});

/// Breadcrumb segments for `query`, skipping its first `skip` key parts.
pub(crate) fn compat_breadcrumbs(
    query: &str,
    skip: usize,
    locale: Locale,
    page_url: &str,
) -> Vec<CompatBreadcrumb> {
    breadcrumbs(query, skip, page_url, &BCD_FEATURES, |url| {
        Page::from_url_with_locale_and_fallback(url, locale)
            .ok()
            .map(|page| page.url().to_string())
    })
}

/// Number of leading key parts shared by all `queries`, always leaving each query its last part.
pub(crate) fn common_parent_parts<'a>(queries: impl IntoIterator<Item = &'a str>) -> usize {
    let mut queries = queries.into_iter();
    let Some(first) = queries.next() else {
        return 0;
    };
    let mut common: Vec<&str> = first.split('.').collect();
    let mut max = common.len() - 1;
    for query in queries {
        let parts: Vec<&str> = query.split('.').collect();
        let shared = common
            .iter()
            .zip(&parts)
            .take_while(|(a, b)| a == b)
            .count();
        common.truncate(shared);
        max = max.min(parts.len() - 1);
    }
    common.len().min(max)
}

fn breadcrumbs(
    query: &str,
    skip: usize,
    page_url: &str,
    features: &HashMap<String, BcdFeature>,
    resolve: impl Fn(&str) -> Option<String>,
) -> Vec<CompatBreadcrumb> {
    let parts: Vec<&str> = query.split('.').collect();
    (skip..parts.len())
        .map(|i| {
            let feature = features.get(&parts[..=i].join("."));
            let html = feature
                .and_then(|feature| feature.description.clone())
                .unwrap_or_else(|| format!("<code>{}</code>", html_escape::encode_text(parts[i])));
            let url = feature
                .and_then(|feature| feature.mdn_url.as_deref())
                .and_then(|mdn_url| feature_url(mdn_url, &resolve))
                .filter(|url| url != page_url);
            CompatBreadcrumb { html, url }
        })
        .collect()
}

/// Maps a BCD `mdn_url` to the URL of an existing page, preferring the locale `resolve` is bound to.
fn feature_url(mdn_url: &str, resolve: impl Fn(&str) -> Option<String>) -> Option<String> {
    let path = mdn_url.strip_prefix("https://developer.mozilla.org")?;
    let (path, fragment) = path.split_once('#').unwrap_or((path, ""));
    let url = resolve(&format!("/{}{path}", Locale::default().as_url_str()))?;
    Some(if fragment.is_empty() {
        url
    } else {
        format!("{url}#{fragment}")
    })
}

fn compat_internal(browser_compat: &[impl AsRef<str>]) -> String {
    if browser_compat.is_empty() {
        return String::new();
    }
    compat_with_keys(browser_compat, BCD_KEYS.as_ref())
}

fn compat_with_keys(browser_compat: &[impl AsRef<str>], keys: Option<&HashSet<String>>) -> String {
    let multiple = browser_compat.len() > 1;
    browser_compat
        .iter()
        .map(|query| {
            if let Some(keys) = keys
                && !keys.contains(query.as_ref())
            {
                tracing::warn!(
                    source = "templ-bcd-missing",
                    ic = get_issue_counter(),
                    query = query.as_ref(),
                    "Unknown browser-compat entry: {}",
                    query.as_ref()
                );
            }
            format!(
                r#"<div class="bc-data" data-query="{}" data-depth="1" data-multiple="{multiple}">
If you're able to see this, something went wrong on this page.
</div>"#,
                query.as_ref()
            )
        })
        .collect::<Vec<String>>()
        .join("\n")
}

#[cfg(test)]
mod test {
    use std::collections::HashMap;

    use rari_types::RariEnv;
    use rari_types::bcd::BcdFeature;

    use super::{breadcrumbs, common_parent_parts, feature_url};
    use crate::error::DocError;
    use crate::pages::json::CompatBreadcrumb;
    use crate::templ::render::{Rendered, decode_ref, render};

    #[test]
    fn test_compat_bcd_keys() {
        use tracing_subscriber::layer::SubscriberExt;

        use super::compat_with_keys;
        use crate::issues::InMemoryLayer;

        let keys = [
            "css",
            "css.types",
            "css.types.color",
            "css.types.color.color-mix",
            "css.types.color.color",
            "css.types.color.color.display-p3",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let valid = "css.types.color.color-mix";
        let invalid = "css.types.color.color.display-p3-linear";
        let cases = vec![
            ("empty", vec![], vec![]),
            ("valid", vec![valid], vec![]),
            ("group", vec!["css.types.color"], vec![]),
            ("missing", vec![invalid], vec![invalid]),
            ("mixed", vec![valid, invalid], vec![invalid]),
            (
                "multiple missing",
                vec![invalid, "css.typo"],
                vec![invalid, "css.typo"],
            ),
            (
                "metadata",
                vec!["browsers.firefox"],
                vec!["browsers.firefox"],
            ),
            (
                "compat metadata",
                vec!["css.types.color.color-mix.__compat"],
                vec!["css.types.color.color-mix.__compat"],
            ),
            ("empty key", vec![""], vec![""]),
        ];
        for (name, queries, expected) in cases {
            let layer = InMemoryLayer::default();
            let subscriber = tracing_subscriber::registry().with(layer.clone());
            let _guard = tracing::subscriber::set_default(subscriber);
            let out = compat_with_keys(&queries, Some(&keys));
            assert_eq!(
                out.matches("class=\"bc-data\"").count(),
                queries.len(),
                "{name}"
            );
            let events = layer.get_events();
            let issues = events
                .get("")
                .map(|issues| issues.clone())
                .unwrap_or_default();
            let actual: Vec<_> = issues
                .iter()
                .map(|issue| {
                    assert!(
                        issue
                            .fields
                            .contains(&("source", "templ-bcd-missing".into())),
                        "{name}"
                    );
                    issue
                        .fields
                        .iter()
                        .find(|(key, _)| *key == "query")
                        .unwrap()
                        .1
                        .as_str()
                })
                .collect();
            assert_eq!(actual, expected, "{name}");
        }
    }

    #[test]
    fn test_compat_none() -> Result<(), DocError> {
        let env = RariEnv {
            ..Default::default()
        };
        let Rendered {
            content, templs, ..
        } = render(&env, r#"{{ compat }}"#, 0)?;
        let out = decode_ref(&content, &templs, None)?;
        assert_eq!(out, r#""#);
        Ok(())
    }

    #[test]
    fn test_compat() -> Result<(), DocError> {
        let env = RariEnv {
            browser_compat: &["javascript.builtins.Array.concat".into()],
            ..Default::default()
        };
        let exp = r#"<div class="bc-data" data-query="javascript.builtins.Array.concat" data-depth="1" data-multiple="false">
If you're able to see this, something went wrong on this page.
</div>"#;
        let Rendered {
            content, templs, ..
        } = render(&env, r#"{{ compat }}"#, 0)?;
        let out = decode_ref(&content, &templs, None)?;
        assert_eq!(out, exp);
        Ok(())
    }

    #[test]
    fn test_compat_multiple() -> Result<(), DocError> {
        let env = RariEnv {
            browser_compat: &[
                "javascript.builtins.Array.concat".into(),
                "javascript.builtins.Array.filter".into(),
            ],
            ..Default::default()
        };
        let exp = r#"<div class="bc-data" data-query="javascript.builtins.Array.concat" data-depth="1" data-multiple="true">
If you're able to see this, something went wrong on this page.
</div>
<div class="bc-data" data-query="javascript.builtins.Array.filter" data-depth="1" data-multiple="true">
If you're able to see this, something went wrong on this page.
</div>"#;
        let Rendered {
            content, templs, ..
        } = render(&env, r#"{{ compat }}"#, 0)?;
        let out = decode_ref(&content, &templs, None)?;
        assert_eq!(out, exp);
        Ok(())
    }

    #[test]
    fn test_feature_url() {
        struct Case {
            name: &'static str,
            mdn_url: &'static str,
            expected: Option<&'static str>,
        }
        // Stands in for a locale where only some pages are translated.
        let resolve = |url: &str| match url {
            "/en-US/docs/Web/API/XMLHttpRequest" => Some("/fr/docs/Web/API/XMLHttpRequest".into()),
            "/en-US/docs/Web/API/Push_API" => Some("/en-US/docs/Web/API/Push_API".into()),
            _ => None,
        };
        let cases = [
            Case {
                name: "translated",
                mdn_url: "https://developer.mozilla.org/docs/Web/API/XMLHttpRequest",
                expected: Some("/fr/docs/Web/API/XMLHttpRequest"),
            },
            Case {
                name: "fallback",
                mdn_url: "https://developer.mozilla.org/docs/Web/API/Push_API",
                expected: Some("/en-US/docs/Web/API/Push_API"),
            },
            Case {
                name: "fragment",
                mdn_url: "https://developer.mozilla.org/docs/Web/API/Push_API#x",
                expected: Some("/en-US/docs/Web/API/Push_API#x"),
            },
            Case {
                name: "missing page",
                mdn_url: "https://developer.mozilla.org/docs/Web/API/Nope",
                expected: None,
            },
            Case {
                name: "foreign origin",
                mdn_url: "https://example.com/docs/Web/API/Push_API",
                expected: None,
            },
        ];
        for Case {
            name,
            mdn_url,
            expected,
        } in cases
        {
            assert_eq!(feature_url(mdn_url, resolve).as_deref(), expected, "{name}");
        }
    }

    #[test]
    fn test_common_parent_parts() {
        struct Case {
            name: &'static str,
            queries: &'static [&'static str],
            expected: usize,
        }
        let cases = [
            Case {
                name: "siblings share interface",
                queries: &[
                    "api.XMLHttpRequest.load_event",
                    "api.XMLHttpRequest.abort_event",
                ],
                expected: 2,
            },
            Case {
                name: "different interfaces",
                queries: &[
                    "api.XMLHttpRequest.load_event",
                    "api.XMLHttpRequestUpload.load_event",
                ],
                expected: 1,
            },
            Case {
                name: "parent and child keep last part",
                queries: &["api.Sanitizer", "api.Sanitizer.get"],
                expected: 1,
            },
            Case {
                name: "nothing shared",
                queries: &["api.Clipboard", "webextensions.api.clipboard"],
                expected: 0,
            },
            Case {
                name: "single query",
                queries: &["api.PushEvent"],
                expected: 1,
            },
            Case {
                name: "single part",
                queries: &["api"],
                expected: 0,
            },
            Case {
                name: "none",
                queries: &[],
                expected: 0,
            },
        ];
        for Case {
            name,
            queries,
            expected,
        } in cases
        {
            assert_eq!(
                common_parent_parts(queries.iter().copied()),
                expected,
                "{name}"
            );
        }
    }

    #[test]
    fn test_breadcrumbs() {
        struct Case {
            name: &'static str,
            query: &'static str,
            skip: usize,
            page_url: &'static str,
            expected: &'static [(&'static str, Option<&'static str>)],
        }
        let feature = |description: Option<&str>, mdn_url: Option<&str>| BcdFeature {
            description: description.map(String::from),
            mdn_url: mdn_url.map(String::from),
        };
        let features: HashMap<String, BcdFeature> = [
            (
                "api.Push",
                feature(
                    None,
                    Some("https://developer.mozilla.org/docs/Web/API/Push_API"),
                ),
            ),
            (
                "api.Push.event",
                feature(
                    Some("<code>push</code> event"),
                    Some("https://developer.mozilla.org/docs/Web/API/Nope"),
                ),
            ),
            ("api.Push.a<b", feature(None, None)),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        let resolve = |url: &str| (url == "/en-US/docs/Web/API/Push_API").then(|| url.to_string());
        let cases = [
            Case {
                name: "description, url, and plain parts",
                query: "api.Push.event",
                skip: 0,
                page_url: "/en-US/docs/Web/API/Other",
                expected: &[
                    ("<code>api</code>", None),
                    ("<code>Push</code>", Some("/en-US/docs/Web/API/Push_API")),
                    ("<code>push</code> event", None),
                ],
            },
            Case {
                name: "skip common parts",
                query: "api.Push.event",
                skip: 2,
                page_url: "/en-US/docs/Web/API/Other",
                expected: &[("<code>push</code> event", None)],
            },
            Case {
                name: "url of the current page is omitted",
                query: "api.Push.event",
                skip: 1,
                page_url: "/en-US/docs/Web/API/Push_API",
                expected: &[
                    ("<code>Push</code>", None),
                    ("<code>push</code> event", None),
                ],
            },
            Case {
                name: "escaped",
                query: "api.Push.a<b",
                skip: 2,
                page_url: "/en-US/docs/Web/API/Other",
                expected: &[("<code>a&lt;b</code>", None)],
            },
        ];
        for Case {
            name,
            query,
            skip,
            page_url,
            expected,
        } in cases
        {
            let expected: Vec<CompatBreadcrumb> = expected
                .iter()
                .map(|(html, url)| CompatBreadcrumb {
                    html: html.to_string(),
                    url: url.map(String::from),
                })
                .collect();
            assert_eq!(
                breadcrumbs(query, skip, page_url, &features, resolve),
                expected,
                "{name}"
            );
        }
    }
}
