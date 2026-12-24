//! A port of CPython 3.13.3's `urllib.parse.urljoin` (PSF-2.0).

use super::urlparse::{urlparse, urlunparse, USES_NETLOC, USES_RELATIVE};
use crate::error::Result;

/// `urllib.parse.urljoin(base, url)`.
pub fn urljoin(base: &str, url: &str) -> Result<String> {
    if base.is_empty() {
        return Ok(url.to_owned());
    }
    if url.is_empty() {
        return Ok(base.to_owned());
    }
    let b = urlparse(base, "")?;
    let mut u = urlparse(url, &b.scheme)?;
    if u.scheme != b.scheme || !USES_RELATIVE.contains(&u.scheme.as_str()) {
        return Ok(url.to_owned());
    }
    if USES_NETLOC.contains(&u.scheme.as_str()) {
        if !u.netloc.is_empty() {
            return Ok(urlunparse(&u));
        }
        u.netloc = b.netloc.clone();
    }
    if u.path.is_empty() && u.params.is_empty() {
        u.path = b.path.clone();
        u.params = b.params.clone();
        if u.query.is_empty() {
            u.query = b.query.clone();
        }
        return Ok(urlunparse(&u));
    }
    let mut base_parts: Vec<&str> = b.path.split('/').collect();
    if base_parts.last() != Some(&"") {
        base_parts.pop();
    }
    let segments: Vec<&str> = if u.path.starts_with('/') {
        u.path.split('/').collect()
    } else {
        let mut s = base_parts;
        s.extend(u.path.split('/'));
        let n = s.len();
        if n > 2 {
            let middle: Vec<&str> = s[1..n - 1]
                .iter()
                .copied()
                .filter(|x| !x.is_empty())
                .collect();
            let (first, last) = (s[0], s[n - 1]);
            s = std::iter::once(first)
                .chain(middle)
                .chain(std::iter::once(last))
                .collect();
        }
        s
    };
    let mut resolved: Vec<&str> = Vec::new();
    for seg in &segments {
        match *seg {
            ".." => {
                resolved.pop();
            }
            "." => {}
            s => resolved.push(s),
        }
    }
    if matches!(segments.last(), Some(&".") | Some(&"..")) {
        resolved.push("");
    }
    let joined = resolved.join("/");
    u.path = if joined.is_empty() {
        "/".to_owned()
    } else {
        joined
    };
    Ok(urlunparse(&u))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_like_cpython() {
        let j = |b, u| urljoin(b, u).unwrap();
        assert_eq!(
            j("http://b.com/d/p.html", "x.html"),
            "http://b.com/d/x.html"
        );
        assert_eq!(j("http://b.com/d/p.html", "#f"), "http://b.com/d/p.html#f");
        assert_eq!(j("http://a/b/c/d;p?q", "../../g"), "http://a/g");
        assert_eq!(j("http://a/b/c/d;p?q", "g;x?y#s"), "http://a/b/c/g;x?y#s");
        assert_eq!(j("http://a/b/c/d;p?q", "//g"), "http://g");
        assert_eq!(j("http://a/b/c/", "."), "http://a/b/c/");
        assert_eq!(j("", "x"), "x");
        assert!(urljoin("http://a/", "http://[::1/").is_err());
    }
}
