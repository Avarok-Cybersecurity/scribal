//! A port of the parts of CPython 3.13.3's `urllib.parse` (PSF-2.0) that `urljoin` needs:
//! the scheme tables, `urlsplit`, `urlparse` and `urlunparse`.

use crate::error::{Error, ErrorKind, Result};

pub(crate) const USES_RELATIVE: &[&str] = &[
    "", "ftp", "http", "gopher", "nntp", "imap", "wais", "file", "https", "shttp", "mms",
    "prospero", "rtsp", "rtsps", "rtspu", "sftp", "svn", "svn+ssh", "ws", "wss",
];
pub(crate) const USES_NETLOC: &[&str] = &[
    "",
    "ftp",
    "http",
    "gopher",
    "nntp",
    "telnet",
    "imap",
    "wais",
    "file",
    "mms",
    "https",
    "shttp",
    "snews",
    "prospero",
    "rtsp",
    "rtsps",
    "rtspu",
    "rsync",
    "svn",
    "svn+ssh",
    "sftp",
    "nfs",
    "git",
    "git+ssh",
    "ws",
    "wss",
    "itms-services",
];
pub(crate) const USES_PARAMS: &[&str] = &[
    "", "ftp", "hdl", "prospero", "http", "imap", "https", "shttp", "rtsp", "rtsps", "rtspu",
    "sip", "sips", "mms", "sftp", "tel",
];

#[derive(Default)]
pub(crate) struct Parts {
    pub(crate) scheme: String,
    pub(crate) netloc: String,
    pub(crate) path: String,
    pub(crate) params: String,
    pub(crate) query: String,
    pub(crate) fragment: String,
}

fn invalid_ipv6() -> Error {
    Error::new(ErrorKind::Value, "Invalid IPv6 URL")
}

pub(crate) fn urlsplit(url: &str, default_scheme: &str) -> Result<Parts> {
    let url: String = url
        .trim_start_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    let mut p = Parts {
        scheme: default_scheme.to_owned(),
        ..Parts::default()
    };
    let mut rest = url.as_str();
    if let Some(i) = rest.find(':') {
        let head = &rest[..i];
        let first_ok = head.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
        if i > 0
            && first_ok
            && head
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"+-.".contains(&c))
        {
            p.scheme = head.to_ascii_lowercase();
            rest = &rest[i + 1..];
        }
    }
    if let Some(after) = rest.strip_prefix("//") {
        let delim = after.find(['/', '?', '#']).unwrap_or(after.len());
        p.netloc = after[..delim].to_owned();
        rest = &after[delim..];
        let (open, close) = (p.netloc.contains('['), p.netloc.contains(']'));
        if open != close {
            return Err(invalid_ipv6());
        }
        if open {
            check_bracketed_netloc(&p.netloc)?;
        }
    }
    if let Some((before, frag)) = rest.split_once('#') {
        p.fragment = frag.to_owned();
        rest = before;
    }
    if let Some((before, q)) = rest.split_once('?') {
        p.query = q.to_owned();
        rest = before;
    }
    p.path = rest.to_owned();
    Ok(p)
}

fn check_bracketed_netloc(netloc: &str) -> Result<()> {
    let host_port = netloc.rsplit_once('@').map_or(netloc, |(_, h)| h);
    let Some((before, bracketed)) = host_port.split_once('[') else {
        return Ok(());
    };
    if !before.is_empty() {
        return Err(invalid_ipv6());
    }
    let (host, port) = bracketed.split_once(']').unwrap_or((bracketed, ""));
    if !port.is_empty() && !port.starts_with(':') {
        return Err(invalid_ipv6());
    }
    let valid = if let Some(rest) = host.strip_prefix('v') {
        rest.split_once('.').is_some_and(|(hex, tail)| {
            !hex.is_empty() && hex.bytes().all(|c| c.is_ascii_hexdigit()) && !tail.is_empty()
        })
    } else {
        host.parse::<std::net::Ipv6Addr>().is_ok()
    };
    if valid {
        Ok(())
    } else {
        Err(Error::new(
            ErrorKind::Value,
            format!("'{host}' does not appear to be an IPv4 or IPv6 address"),
        ))
    }
}

pub(crate) fn urlparse(url: &str, default_scheme: &str) -> Result<Parts> {
    let mut p = urlsplit(url, default_scheme)?;
    if USES_PARAMS.contains(&p.scheme.as_str()) && p.path.contains(';') {
        let i = match p.path.rfind('/') {
            Some(slash) => p.path[slash..].find(';').map(|o| slash + o),
            None => p.path.find(';'),
        };
        if let Some(i) = i {
            p.params = p.path[i + 1..].to_owned();
            p.path.truncate(i);
        }
    }
    Ok(p)
}

pub(crate) fn urlunparse(p: &Parts) -> String {
    let mut url = p.path.clone();
    if !p.params.is_empty() {
        url = format!("{url};{}", p.params);
    }
    if !p.netloc.is_empty() {
        if !url.is_empty() && !url.starts_with('/') {
            url.insert(0, '/');
        }
        url = format!("//{}{url}", p.netloc);
    } else if url.starts_with("//")
        || (!p.scheme.is_empty()
            && USES_NETLOC.contains(&p.scheme.as_str())
            && (url.is_empty() || url.starts_with('/')))
    {
        url = format!("//{url}");
    }
    if !p.scheme.is_empty() {
        url = format!("{}:{url}", p.scheme);
    }
    if !p.query.is_empty() {
        url = format!("{url}?{}", p.query);
    }
    if !p.fragment.is_empty() {
        url = format!("{url}#{}", p.fragment);
    }
    url
}
