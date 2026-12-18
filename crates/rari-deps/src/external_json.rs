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
        let buf = get(url)?.error_for_status()?.bytes()?;

        if package_path.exists() {
            fs::remove_dir_all(&package_path)?;
        }
        fs::create_dir_all(&package_path)?;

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

#[cfg(test)]
mod test {
    use std::io::{Read, Write as _};
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    fn serve_once(status: &'static str, body: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/examples.json", listener.local_addr().unwrap());
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut request = [0; 1024];
                let _ = stream.read(&mut request);
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        url
    }

    #[test]
    fn test_get_json_downloads_and_records_url() {
        let dir = tempfile::tempdir().unwrap();
        let url = serve_once("200 OK", r#"[{"name":"ok"}]"#);

        get_json("test", &url, dir.path()).unwrap();

        let data = fs::read_to_string(dir.path().join("test/data.json")).unwrap();
        assert_eq!(data, r#"[{"name":"ok"}]"#);
        let last_checked: LastChecked = serde_json::from_str(
            &fs::read_to_string(dir.path().join("test/last_check.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(last_checked.url.as_deref(), Some(url.as_str()));
    }

    #[test]
    fn test_get_json_keeps_cache_on_http_error() {
        let dir = tempfile::tempdir().unwrap();
        let good_url = serve_once("200 OK", r#"[{"name":"good"}]"#);
        get_json("test", &good_url, dir.path()).unwrap();
        let last_check_before =
            fs::read_to_string(dir.path().join("test/last_check.json")).unwrap();

        let bad_url = serve_once("404 Not Found", "404: Not Found");
        let err = get_json("test", &bad_url, dir.path()).unwrap_err();

        assert!(matches!(err, DepsError::FetchError(_)), "{err}");
        assert_eq!(
            fs::read_to_string(dir.path().join("test/data.json")).unwrap(),
            r#"[{"name":"good"}]"#
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("test/last_check.json")).unwrap(),
            last_check_before
        );
    }
}
