use std::env;
use std::path::Path;

use crate::error::DepsError;
use crate::external_json::get_json;

const DEFAULT_WEB_EXT_EXAMPLES_URL: &str =
    "https://raw.githubusercontent.com/mdn/webextensions-examples/main/examples.json";

pub fn update_web_ext_examples(base_path: &Path) -> Result<(), DepsError> {
    let url = env::var("WEB_EXT_EXAMPLES_URL")
        .unwrap_or_else(|_| DEFAULT_WEB_EXT_EXAMPLES_URL.to_string());
    get_json("web_ext_examples", &url, base_path)?;
    Ok(())
}
