//! Checks each entry's URL for dead sites and parked domains.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use laravel::http::client::{self, reqwest};
use laravel::prelude::*;
use laravel::stream::TryStreamExt;

use crate::models::IndexStatus;

const USER_AGENT: &str = "Mozilla/5.0 (compatible; theindex.fyi/linkchecker)";

// strings that appear in parking and expired-domain pages
const PARKING_SIGNALS: [&str; 15] = [
    "domain for sale",
    "buy this domain",
    "this domain is for sale",
    "this domain has been registered",
    "domain is parked",
    "domain parking",
    "parked domain",
    "godaddy.com",
    "myparkingpage",
    "sedo.com",
    "hugedomains.com",
    "afternic.com",
    "namecheap.com/domains/registration",
    "dan.com/buy",
    "undeveloped.com",
];

const MAX_REDIRECTS: usize = 5;

// parking signals appear near the top of the page; don't download more than this
const MAX_BODY_BYTES: usize = 512 * 1024;

/// Resolves hostnames to IP addresses. Tests swap in a fake so they never touch real DNS.
pub struct HostResolver {
    fake: Option<HashMap<String, Vec<IpAddr>>>,
}

impl HostResolver {
    pub fn system() -> Self {
        HostResolver { fake: None }
    }

    pub fn fake<'a>(records: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let mut fake: HashMap<String, Vec<IpAddr>> = HashMap::new();

        for (host, address) in records {
            let address = address.parse().expect("fake DNS records hold IP addresses");
            fake.entry(host.to_owned()).or_default().push(address);
        }

        HostResolver { fake: Some(fake) }
    }

    pub async fn resolve(&self, host: &str) -> Vec<IpAddr> {
        if let Ok(address) = host.parse::<IpAddr>() {
            return vec![address];
        }

        match &self.fake {
            Some(records) => records.get(host).cloned().unwrap_or_default(),
            None => tokio::net::lookup_host((host, 0))
                .await
                .map(|addresses| addresses.map(|address| address.ip()).collect())
                .unwrap_or_default(),
        }
    }
}

pub async fn check(url: &str, resolver: &HostResolver) -> IndexStatus {
    let Ok((status, body)) = fetch(url, resolver).await else {
        return IndexStatus::Dead;
    };

    if !status.is_success() {
        return IndexStatus::Inactive;
    }

    let body = body.to_lowercase();

    if PARKING_SIGNALS.iter().any(|signal| body.contains(signal)) {
        return IndexStatus::Inactive;
    }

    IndexStatus::Active
}

/// Follow redirects by hand so every hop is checked against private addresses.
async fn fetch(url: &str, resolver: &HostResolver) -> laravel::Result<(StatusCode, String)> {
    let mut url = reqwest::Url::parse(url)?;

    for _ in 0..=MAX_REDIRECTS {
        let (status, location, body) = request(&url, resolver).await?;

        match location.filter(|location| status.is_redirection() && !location.is_empty()) {
            Some(location) => url = url.join(&location)?,
            None => return Ok((status, body)),
        }
    }

    Err(laravel::Error::msg("Too many redirects"))
}

async fn request(url: &reqwest::Url, resolver: &HostResolver) -> laravel::Result<(StatusCode, Option<String>, String)> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(laravel::Error::msg(format!("Refusing to fetch {url}")));
    }

    let Some(host) = url.host_str().map(|host| host.trim_matches(['[', ']']).to_owned()) else {
        return Err(laravel::Error::msg(format!("Refusing to fetch {url}")));
    };
    let port = url.port_or_known_default().unwrap_or(80);
    let address = public_address(&host, resolver).await?;

    let response = client::get(url.as_str())
        .header("user-agent", USER_AGENT)
        .timeout(15.seconds())
        .configure_transport(move |transport| {
            // connect to the address we vetted, so DNS can't change between check and request
            transport
                .redirect(reqwest::redirect::Policy::none())
                .resolve(&host, SocketAddr::new(address, port))
        })
        .stream()
        .await?;

    let status = response.status();
    let location = response.header("location").map(str::to_owned);

    let mut body = Vec::new();
    let mut chunks = response.chunks();
    while let Some(chunk) = chunks.try_next().await? {
        body.extend_from_slice(&chunk);
        if body.len() >= MAX_BODY_BYTES {
            body.truncate(MAX_BODY_BYTES);
            break;
        }
    }

    Ok((status, location, String::from_utf8_lossy(&body).into_owned()))
}

async fn public_address(host: &str, resolver: &HostResolver) -> laravel::Result<IpAddr> {
    let addresses = resolver.resolve(host).await;

    let Some(first) = addresses.first().copied() else {
        return Err(laravel::Error::msg(format!("{host} does not resolve")));
    };

    if let Some(private) = addresses.iter().find(|address| !is_public(**address)) {
        return Err(laravel::Error::msg(format!(
            "{host} resolves to non-public address {private}"
        )));
    }

    Ok(first)
}

/// Rejects loopback, private, link-local (cloud metadata), CGNAT and reserved ranges.
pub fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => is_public_v4(address),
        IpAddr::V6(address) => match address.to_ipv4_mapped() {
            Some(mapped) => is_public_v4(mapped),
            None => is_public_v6(address),
        },
    }
}

fn is_public_v4(address: Ipv4Addr) -> bool {
    let [a, b, ..] = address.octets();

    !(address.is_unspecified()
        || address.is_loopback()
        || address.is_private()
        || address.is_link_local()
        || address.is_broadcast()
        || address.is_documentation()
        || address.is_multicast()
        || a == 0
        || (a == 100 && (64..=127).contains(&b))
        || (a == 192 && b == 0 && address.octets()[2] == 0)
        || (a == 198 && (18..=19).contains(&b))
        || a >= 240)
}

fn is_public_v6(address: Ipv6Addr) -> bool {
    let first = address.segments()[0];

    !(address.is_unspecified()
        || address.is_loopback()
        || address.is_multicast()
        || (first & 0xfe00) == 0xfc00
        || (first & 0xffc0) == 0xfe80
        || (first == 0x2001 && address.segments()[1] == 0x0db8)
        || (first == 0x0100 && address.segments()[1..4] == [0, 0, 0])
        || (first == 0x2001 && address.segments()[1] < 0x0200)
        || first == 0x2002
        || first == 0x0064)
}
