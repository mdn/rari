use std::env::{self, VarError};
use std::path::Path;

use tracing::info;
use url::Url;

use crate::error::DepsError;
use crate::external_json::get_json;

const WEB_EXT_EXAMPLES_URL_VAR: &str = "RARI_WEB_EXT_EXAMPLES_URL";
const DEFAULT_WEB_EXT_EXAMPLES_URL: &str =
    "https://raw.githubusercontent.com/mdn/webextensions-examples/main/examples.json";

fn resolve_url(var: Result<String, VarError>) -> Result<String, DepsError> {
    match var {
        Ok(url) => {
            Url::parse(&url).map_err(|source| DepsError::InvalidEnvUrl {
                var: WEB_EXT_EXAMPLES_URL_VAR,
                value: url.clone(),
                source,
            })?;
            info!("Using {WEB_EXT_EXAMPLES_URL_VAR}: {url}");
            Ok(url)
        }
        Err(VarError::NotPresent) => Ok(DEFAULT_WEB_EXT_EXAMPLES_URL.to_string()),
        Err(source) => Err(DepsError::InvalidEnvVar {
            var: WEB_EXT_EXAMPLES_URL_VAR,
            source,
        }),
    }
}

pub fn update_web_ext_examples(base_path: &Path) -> Result<(), DepsError> {
    let url = resolve_url(env::var(WEB_EXT_EXAMPLES_URL_VAR))?;
    get_json("web_ext_examples", &url, base_path)?;
    Ok(())
}

#[cfg(test)]
mod test {
    use std::ffi::OsString;

    use super::*;

    #[test]
    fn unset_uses_default() {
        assert_eq!(
            resolve_url(Err(VarError::NotPresent)).unwrap(),
            DEFAULT_WEB_EXT_EXAMPLES_URL
        );
    }

    #[test]
    fn override_is_used() {
        let url =
            "https://raw.githubusercontent.com/me/webextensions-examples/branch/examples.json";
        assert_eq!(resolve_url(Ok(url.to_string())).unwrap(), url);
    }

    #[test]
    fn empty_is_an_error_naming_the_variable() {
        let err = resolve_url(Ok(String::new())).unwrap_err();
        assert_eq!(
            err.to_string(),
            "Invalid `RARI_WEB_EXT_EXAMPLES_URL` \"\": relative URL without a base"
        );
    }

    #[test]
    fn not_unicode_is_an_error_naming_the_variable() {
        let err = resolve_url(Err(VarError::NotUnicode(OsString::from("x")))).unwrap_err();
        assert!(
            err.to_string()
                .starts_with("Invalid `RARI_WEB_EXT_EXAMPLES_URL`: ")
        );
    }
}
