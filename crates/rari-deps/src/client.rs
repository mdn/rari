use reqwest::Certificate;
use reqwest::blocking::{ClientBuilder, Response};
use std::error::Error;
use std::path::Path;
use std::sync::LazyLock;
use std::{env, fs};
use tracing::warn;
use url::Url;

use crate::error::DepsError;

static SSL_CERT_FILE_CERTS: LazyLock<Vec<Certificate>> = LazyLock::new(ssl_cert_file_certs);

fn client_builder() -> ClientBuilder {
    let client_builder = ClientBuilder::new().user_agent("mdn/rari");
    // Keep working on Linux systems without a CA bundle (e.g. slim container images).
    #[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
    let client_builder = client_builder.tls_certs_merge(
        webpki_root_certs::TLS_SERVER_ROOT_CERTS
            .iter()
            .flat_map(|cert| Certificate::from_der(cert)),
    );
    client_builder
}

pub fn get(url: impl AsRef<str>) -> Result<Response, DepsError> {
    let url = Url::parse(url.as_ref())?;
    let mut req_builder = client_builder()
        .tls_certs_merge(SSL_CERT_FILE_CERTS.iter().cloned())
        .build()?
        .get(url.as_ref());

    // check if the URL's host is api.github.com
    if url.host_str() == Some("api.github.com") {
        // Use GH_TOKEN or GITHUB_TOKEN if set to avoid rate limiting.
        if let Ok(token) = env::var("GH_TOKEN").or_else(|_| env::var("GITHUB_TOKEN")) {
            req_builder = req_builder.bearer_auth(token);
        } else if env::var("GITHUB_ACTIONS").as_deref() == Ok("true") {
            eprintln!(
                "::warning::Cannot authenticate GitHub API request. (Provide GH_TOKEN or GITHUB_TOKEN to get a higher rate limit.)"
            );
        }
    }

    Ok(req_builder.send()?)
}

/// Certificates from `SSL_CERT_FILE`, which the macOS and Windows verifiers ignore, so CAs passed
/// only that way (e.g. by TLS-intercepting proxies) are trusted on every platform.
fn ssl_cert_file_certs() -> Vec<Certificate> {
    // The Linux verifier loads `SSL_CERT_FILE` itself, skipping invalid certificates.
    if cfg!(all(
        unix,
        not(target_vendor = "apple"),
        not(target_os = "android")
    )) {
        return vec![];
    }
    let Some(path) = env::var_os("SSL_CERT_FILE") else {
        return vec![];
    };
    certs_from_pem_file(Path::new(&path)).unwrap_or_else(|e| {
        warn!("Ignoring SSL_CERT_FILE ({}): {e}", path.display());
        vec![]
    })
}

fn certs_from_pem_file(path: &Path) -> Result<Vec<Certificate>, String> {
    let pem = fs::read(path).map_err(|e| e.to_string())?;
    let certs = Certificate::from_pem_bundle(&pem).map_err(|e| e.to_string())?;
    if certs.is_empty() {
        return Err("no certificates found".to_string());
    }
    // The verifier rejects invalid certificates only when the client is built.
    client_builder()
        .tls_certs_merge(certs.clone())
        .build()
        .map_err(|e| {
            e.source()
                .map_or_else(|| e.to_string(), ToString::to_string)
        })?;
    Ok(certs)
}

#[cfg(test)]
mod test {
    use super::*;

    const CERT: &str = "-----BEGIN CERTIFICATE-----
MIIBYjCCAQigAwIBAgIUI3BIbMDuhsTpGmYJ18l0dKoClaAwCgYIKoZIzj0EAwIw
FzEVMBMGA1UEAwwMcmFyaSB0ZXN0IENBMB4XDTI2MTIxODE1MjMyOFoXDTM2MTIx
NTE1MjMyOFowFzEVMBMGA1UEAwwMcmFyaSB0ZXN0IENBMFkwEwYHKoZIzj0CAQYI
KoZIzj0DAQcDQgAEKDJKav8vL1fUGlMdrlknaUXInQie/3mvT9DlintK3+gfSDVe
RpLlwzWmoswi2/csoE/HmfCrf2M4a04lgT+75KMyMDAwHQYDVR0OBBYEFJVaqeR7
SuXt2x1t7TtEs8t96VSRMA8GA1UdEwEB/wQFMAMBAf8wCgYIKoZIzj0EAwIDSAAw
RQIhAI/Dud3EfivOWVACcbnR8ClEvEC/jiLrp4ICkwC3IOBIAiAkfi0++hFUk4uh
v5dd60qdXbTVqaqG+B5kJCEVix4q7w==
-----END CERTIFICATE-----
";
    const INVALID_CERT: &str = "-----BEGIN CERTIFICATE-----
dGhpcyBpcyBub3QgREVS
-----END CERTIFICATE-----
";

    #[test]
    fn test_certs_from_pem_file() {
        struct Case {
            name: &'static str,
            /// `None` leaves the file missing.
            content: Option<String>,
            /// Number of certificates, or `None` if the file is rejected.
            expected: Option<usize>,
        }

        let cases = vec![
            Case {
                name: "missing file",
                content: None,
                expected: None,
            },
            Case {
                name: "empty file",
                content: Some(String::new()),
                expected: None,
            },
            Case {
                name: "not PEM",
                content: Some("not a certificate".to_string()),
                expected: None,
            },
            Case {
                name: "invalid certificate",
                content: Some(INVALID_CERT.to_string()),
                expected: None,
            },
            Case {
                name: "valid and invalid certificate",
                content: Some(format!("{CERT}{INVALID_CERT}")),
                expected: None,
            },
            Case {
                name: "single certificate",
                content: Some(CERT.to_string()),
                expected: Some(1),
            },
            Case {
                name: "bundle",
                content: Some(format!("{CERT}{CERT}")),
                expected: Some(2),
            },
        ];

        let dir = tempfile::tempdir().unwrap();
        for case in cases {
            let path = dir.path().join("bundle.pem");
            match &case.content {
                Some(content) => fs::write(&path, content).unwrap(),
                None => drop(fs::remove_file(&path)),
            }
            let actual = certs_from_pem_file(&path).ok().map(|certs| certs.len());
            assert_eq!(actual, case.expected, "{}", case.name);
        }
    }
}
