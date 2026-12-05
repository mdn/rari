use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, Utc};
use rari_utils::io::read_to_string;
use serde::{Deserialize, Serialize};

use crate::client::get;
use crate::error::DepsError;

#[derive(Deserialize, Serialize, Default, Debug)]
pub struct LastChecked {
    pub latest_last_check: Option<DateTime<Utc>>,
    #[serde(default)]
    pub url: Option<String>,
}

pub fn get_json(name: &str, url: &str, out_path: &Path) -> Result<Option<PathBuf>, DepsError> {
    let package_path = out_path.join(name);
    let last_check_path = package_path.join("last_check.json");
    let now = Utc::now();
    let current = read_to_string(last_check_path)
        .ok()
        .and_then(|current| serde_json::from_str::<LastChecked>(&current).ok())
        .unwrap_or_default();
    let stale = current.latest_last_check.unwrap_or_default() < now - Duration::days(1);
    let url_changed = current.url.as_deref() != Some(url);
    if stale || url_changed {
        if package_path.exists() {
            fs::remove_dir_all(&package_path)?;
        }
        fs::create_dir_all(&package_path)?;
        let buf = get(url)?.bytes()?;

        let out_file = package_path.join("data.json");
        let file = File::create(out_file).unwrap();
        let mut buffed = BufWriter::new(file);
        buffed.write_all(buf.as_ref())?;

        fs::write(
            package_path.join("last_check.json"),
            serde_json::to_string_pretty(&LastChecked {
                latest_last_check: Some(now),
                url: Some(url.to_string()),
            })?,
        )?;
    }
    Ok(None)
}
