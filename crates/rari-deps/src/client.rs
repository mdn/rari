use reqwest::blocking::{ClientBuilder, Response};
use std::env;
use url::Url;

use crate::error::DepsError;

fn client_builder() -> ClientBuilder {
    let client_builder = ClientBuilder::new().user_agent("mdn/rari");
    // Keep working on Linux systems without a CA bundle (e.g. slim container images).
    #[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
    let client_builder = client_builder.tls_certs_merge(
        webpki_root_certs::TLS_SERVER_ROOT_CERTS
            .iter()
            .flat_map(|cert| reqwest::Certificate::from_der(cert)),
    );
    client_builder
}

pub fn get(url: impl AsRef<str>) -> Result<Response, DepsError> {
    let url = Url::parse(url.as_ref())?;
    let mut req_builder = client_builder().build()?.get(url.as_ref());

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
