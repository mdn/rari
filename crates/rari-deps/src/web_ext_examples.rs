use std::path::Path;

use serde::Deserialize;
use tracing::info;
use url::Url;

use crate::error::DepsError;
use crate::external_json::get_json;

const DEFAULT_WEB_EXT_EXAMPLES_URL: &str =
    "https://raw.githubusercontent.com/mdn/webextensions-examples/main/examples.json";

// Keep in sync with `WebExtExample` in rari-doc/src/helpers/web_ext_examples.rs.
#[derive(Deserialize)]
pub struct WebExtExample {
    pub name: String,
    pub description: String,
    pub javascript_apis: Vec<String>,
}

pub fn update_web_ext_examples(base_path: &Path, url: Option<&Url>) -> Result<(), DepsError> {
    let url = match url {
        Some(url) => {
            info!("Using WebExtensions examples URL: {url}");
            url.as_str()
        }
        None => DEFAULT_WEB_EXT_EXAMPLES_URL,
    };
    get_json::<Vec<WebExtExample>>("web_ext_examples", url, base_path)?;
    Ok(())
}

#[cfg(test)]
mod test {
    use std::fs;

    use super::*;
    use crate::external_json::test::serve_once;

    const EXAMPLES: &str = r#"[{"name":"a","description":"b","javascript_apis":["tabs.query"]}]"#;

    #[test]
    fn downloads_examples_from_override_url() {
        let dir = tempfile::tempdir().unwrap();
        let url = Url::parse(&serve_once("200 OK", EXAMPLES)).unwrap();

        update_web_ext_examples(dir.path(), Some(&url)).unwrap();

        assert_eq!(
            fs::read_to_string(dir.path().join("web_ext_examples/data.json")).unwrap(),
            EXAMPLES
        );
    }

    #[test]
    fn rejects_examples_missing_a_field_and_keeps_cache() {
        let dir = tempfile::tempdir().unwrap();
        let good_url = Url::parse(&serve_once("200 OK", EXAMPLES)).unwrap();
        update_web_ext_examples(dir.path(), Some(&good_url)).unwrap();

        let bad_url =
            Url::parse(&serve_once("200 OK", r#"[{"name":"a","description":"b"}]"#)).unwrap();
        let err = update_web_ext_examples(dir.path(), Some(&bad_url)).unwrap_err();

        assert!(matches!(err, DepsError::InvalidJson { .. }), "{err}");
        assert_eq!(
            fs::read_to_string(dir.path().join("web_ext_examples/data.json")).unwrap(),
            EXAMPLES
        );
    }
}
