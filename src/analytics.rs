//! Helpers for counting visits without counting bots or the same visitor twice.

use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use sha2::{Digest, Sha256};

const BOT_SIGNATURES: [&str; 9] = [
    "bot",
    "crawl",
    "spider",
    "slurp",
    "curl",
    "wget",
    "facebookexternalhit",
    "twitterbot",
    "linkedinbot",
];

pub fn is_bot(request: &Request) -> bool {
    let agent = request.header("user-agent").unwrap_or_default().to_lowercase();

    BOT_SIGNATURES.iter().any(|signature| agent.contains(signature))
}

/// Whether this is the visitor's first hit on `scope` this hour. Bots never count.
pub async fn counts_as_new_visit(scope: &str, request: &Request) -> laravel::Result<bool> {
    if is_bot(request) {
        return Ok(false);
    }

    // hash the IP so the cache never holds raw visitor addresses
    let visitor = Sha256::digest(request.ip().to_string());
    let key = format!("{scope}:{visitor:x}");

    Ok(rate_limit::attempt(&key, Limit::per_hour(1)).await?.is_ok())
}

/// Reduce a `Referer` header to a bare hostname, dropping anything malformed and self-referrals.
pub fn clean_referrer(referrer: Option<&str>, app_url: &str) -> Option<String> {
    let host = host_of(referrer?)?;

    // only store real hostnames; the header is attacker-controlled
    let valid = host.parse::<std::net::IpAddr>().is_err()
        && host.len() <= 255
        && host.contains('.')
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        });

    if !valid {
        return None;
    }

    if let Some(app_host) = host_of(app_url)
        && (host == app_host || host.ends_with(&format!(".{app_host}")))
    {
        return None;
    }

    Some(host)
}

fn host_of(url: &str) -> Option<String> {
    let url = laravel::http::client::reqwest::Url::parse(url).ok()?;

    url.host_str().map(str::to_lowercase)
}
