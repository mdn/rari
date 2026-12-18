use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use rari_types::bcd::BcdFeature;
use rari_types::globals::deps;
use rari_utils::io::read_to_string;
use serde_json::Value;

use crate::error::DepsError;
use crate::npm::get_package;

pub fn update_bcd(base_path: &Path) -> Result<(), DepsError> {
    let package_path = base_path.join("@mdn/browser-compat-data");
    get_package("@mdn/browser-compat-data", &deps().bcd, base_path)?;
    ensure_data(&package_path)?;
    get_package("web-specs", &deps().web_specs, base_path)?;
    Ok(())
}

pub fn gather_spec_urls(value: &Value, path: &str, map: &mut HashMap<String, Vec<String>>) {
    match &value["__compat"]["spec_url"] {
        Value::String(spec_url) => {
            map.insert(path.to_string(), vec![spec_url.clone()]);
        }
        Value::Array(spec_urls) => {
            map.insert(
                path.to_string(),
                spec_urls
                    .iter()
                    .filter_map(|s| s.as_str().map(String::from))
                    .collect(),
            );
        }
        _ => {}
    };
    if let Value::Object(o) = value {
        for (k, v) in o.iter().filter(|(k, _)| *k != "__compat") {
            gather_spec_urls(
                v,
                &format!("{path}{}{k}", if path.is_empty() { "" } else { "." }),
                map,
            )
        }
    }
}

fn gather_bcd_keys(value: &Value, path: &str, keys: &mut HashSet<String>) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    let mut has_compat = object.contains_key("__compat");
    for (key, value) in object.iter().filter(|(key, _)| *key != "__compat") {
        let child = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        has_compat |= gather_bcd_keys(value, &child, keys);
    }
    if has_compat && !path.is_empty() {
        keys.insert(path.to_string());
    }
    has_compat
}

fn gather_features(value: &Value, path: &str, map: &mut HashMap<String, BcdFeature>) {
    let compat = &value["__compat"];
    let non_empty = |field: &str| {
        compat[field]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    let feature = BcdFeature {
        description: non_empty("description"),
        mdn_url: non_empty("mdn_url"),
    };
    if feature != BcdFeature::default() {
        map.insert(path.to_string(), feature);
    }
    if let Value::Object(o) = value {
        for (k, v) in o.iter().filter(|(k, _)| *k != "__compat") {
            let child = if path.is_empty() {
                k.clone()
            } else {
                format!("{path}.{k}")
            };
            gather_features(v, &child, map);
        }
    }
}

fn extract_data(package_path: &Path) -> Result<(), DepsError> {
    let text = read_to_string(package_path.join("package/data.json"))?;
    let json: Value = serde_json::from_str(&text)?;
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    gather_spec_urls(&json, "", &mut map);
    let spec_urls_out_path = package_path.join("spec_urls.json");
    fs::write(spec_urls_out_path, serde_json::to_string(&map)?)?;
    let mut keys = HashSet::new();
    gather_bcd_keys(&json, "", &mut keys);
    let bcd_keys_out_path = package_path.join("bcd_keys.json");
    fs::write(bcd_keys_out_path, serde_json::to_string(&keys)?)?;
    let mut features = HashMap::new();
    gather_features(&json, "", &mut features);
    let features_out_path = package_path.join("bcd_features.json");
    fs::write(features_out_path, serde_json::to_string(&features)?)?;
    Ok(())
}

/// Regenerates derived BCD data if an interrupted run left any file missing or truncated.
fn ensure_data(package_path: &Path) -> Result<(), DepsError> {
    let spec_urls_valid = read_to_string(package_path.join("spec_urls.json"))
        .ok()
        .and_then(|data| serde_json::from_str::<HashMap<String, Vec<String>>>(&data).ok())
        .is_some();
    let bcd_keys_valid = read_to_string(package_path.join("bcd_keys.json"))
        .ok()
        .and_then(|data| serde_json::from_str::<HashSet<String>>(&data).ok())
        .is_some();
    let bcd_features_valid = read_to_string(package_path.join("bcd_features.json"))
        .ok()
        .and_then(|data| serde_json::from_str::<HashMap<String, BcdFeature>>(&data).ok())
        .is_some();
    if !spec_urls_valid || !bcd_keys_valid || !bcd_features_valid {
        extract_data(package_path)?;
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use super::{ensure_data, gather_bcd_keys, gather_features};
    use rari_types::bcd::BcdFeature;
    use serde_json::json;
    use std::collections::{HashMap, HashSet};
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_ensure_data() {
        struct Case {
            name: &'static str,
            spec_urls: Option<&'static str>,
            bcd_keys: Option<&'static str>,
            bcd_features: Option<&'static str>,
            unchanged: bool,
        }

        const VALID_SPEC_URLS: &str = "{\n  \"css.types.color\": [\"url\"]\n}";
        const VALID_BCD_KEYS: &str = "[\"css.types.color\"]";
        const VALID_BCD_FEATURES: &str =
            "{\n  \"css.types.color\": {\"description\": \"<code>color</code>\"}\n}";

        let cases = [
            Case {
                name: "missing",
                spec_urls: None,
                bcd_keys: None,
                bcd_features: None,
                unchanged: false,
            },
            Case {
                name: "invalid spec urls",
                spec_urls: Some("not json"),
                bcd_keys: Some("[]"),
                bcd_features: Some("{}"),
                unchanged: false,
            },
            Case {
                name: "invalid bcd keys",
                spec_urls: Some("{}"),
                bcd_keys: Some("not json"),
                bcd_features: Some("{}"),
                unchanged: false,
            },
            Case {
                name: "missing bcd features",
                spec_urls: Some(VALID_SPEC_URLS),
                bcd_keys: Some(VALID_BCD_KEYS),
                bcd_features: None,
                unchanged: false,
            },
            Case {
                name: "valid",
                spec_urls: Some(VALID_SPEC_URLS),
                bcd_keys: Some(VALID_BCD_KEYS),
                bcd_features: Some(VALID_BCD_FEATURES),
                unchanged: true,
            },
        ];

        for Case {
            name,
            spec_urls,
            bcd_keys,
            bcd_features,
            unchanged,
        } in cases
        {
            let dir = tempdir().unwrap();
            let package_path = dir.path();
            fs::create_dir(package_path.join("package")).unwrap();
            fs::write(
                package_path.join("package/data.json"),
                json!({
                    "css": {"types": {"color": {"__compat": {
                        "spec_url": "url",
                        "description": "<code>color</code>",
                        "mdn_url": "https://developer.mozilla.org/docs/Web/CSS/color_value"
                    }}}}
                })
                .to_string(),
            )
            .unwrap();
            if let Some(spec_urls) = spec_urls {
                fs::write(package_path.join("spec_urls.json"), spec_urls).unwrap();
            }
            if let Some(bcd_keys) = bcd_keys {
                fs::write(package_path.join("bcd_keys.json"), bcd_keys).unwrap();
            }
            if let Some(bcd_features) = bcd_features {
                fs::write(package_path.join("bcd_features.json"), bcd_features).unwrap();
            }

            ensure_data(package_path).unwrap();

            let actual_spec_urls = fs::read_to_string(package_path.join("spec_urls.json")).unwrap();
            let actual_bcd_keys = fs::read_to_string(package_path.join("bcd_keys.json")).unwrap();
            let actual_bcd_features =
                fs::read_to_string(package_path.join("bcd_features.json")).unwrap();
            if unchanged {
                assert_eq!(actual_spec_urls, VALID_SPEC_URLS, "{name}");
                assert_eq!(actual_bcd_keys, VALID_BCD_KEYS, "{name}");
                assert_eq!(actual_bcd_features, VALID_BCD_FEATURES, "{name}");
            } else {
                assert_eq!(
                    serde_json::from_str::<HashMap<String, BcdFeature>>(&actual_bcd_features)
                        .unwrap(),
                    HashMap::from([(
                        "css.types.color".to_string(),
                        BcdFeature {
                            description: Some("<code>color</code>".to_string()),
                            mdn_url: Some(
                                "https://developer.mozilla.org/docs/Web/CSS/color_value"
                                    .to_string()
                            ),
                        }
                    )]),
                    "{name}"
                );
                assert_eq!(
                    serde_json::from_str::<serde_json::Value>(&actual_spec_urls).unwrap(),
                    json!({"css.types.color": ["url"]}),
                    "{name}"
                );
                assert_eq!(
                    serde_json::from_str::<HashSet<String>>(&actual_bcd_keys).unwrap(),
                    HashSet::from([
                        "css".to_string(),
                        "css.types".to_string(),
                        "css.types.color".to_string(),
                    ]),
                    "{name}"
                );
            }
        }
    }

    #[test]
    fn test_gather_features() {
        let data = json!({
            "css": {"types": {"color": {
                "hsl": {"__compat": {"description": "<code>hsl()</code>"}},
                "hwb": {"__compat": {"mdn_url": "https://developer.mozilla.org/docs/x"}},
                "lab": {"__compat": {"description": "", "mdn_url": ""}},
                "rgb": {"__compat": {"support": {}}}
            }}}
        });
        let mut map = HashMap::new();

        gather_features(&data, "", &mut map);

        assert_eq!(
            map,
            HashMap::from([
                (
                    "css.types.color.hsl".to_string(),
                    BcdFeature {
                        description: Some("<code>hsl()</code>".to_string()),
                        mdn_url: None,
                    }
                ),
                (
                    "css.types.color.hwb".to_string(),
                    BcdFeature {
                        description: None,
                        mdn_url: Some("https://developer.mozilla.org/docs/x".to_string()),
                    }
                ),
            ])
        );
    }

    #[test]
    fn test_gather_bcd_keys() {
        let data = json!({
            "css": {"types": {"color": {
                "color-mix": {"__compat": {"support": {}}},
                "color": {"display-p3": {"__compat": {"support": {}}}}
            }}},
            "browsers": {"firefox": {"name": "Firefox"}}
        });
        let mut keys = HashSet::new();

        gather_bcd_keys(&data, "", &mut keys);

        assert_eq!(
            keys,
            HashSet::from([
                "css".to_string(),
                "css.types".to_string(),
                "css.types.color".to_string(),
                "css.types.color.color-mix".to_string(),
                "css.types.color.color".to_string(),
                "css.types.color.color.display-p3".to_string(),
            ])
        );
    }
}
