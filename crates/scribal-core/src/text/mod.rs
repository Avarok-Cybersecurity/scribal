//! Pure text utilities with CPython semantics: character classes, entities, escaping,
//! wrapping, table padding, CSS helpers and URL joining.

pub mod bigdec;
pub mod chars;
pub mod css;
pub mod entities;
pub mod escape;
pub mod intlimit;
pub mod optwrap;
pub mod pad;
pub mod pyint;
pub mod urljoin;
pub mod urlparse;
pub mod wrap;

/// `utils.hn(tag)`: the heading level of `h1`..`h9`, else 0.
pub fn hn(tag: &str) -> usize {
    let b = tag.as_bytes();
    if b.len() == 2 && b[0] == b'h' && (b'1'..=b'9').contains(&b[1]) {
        (b[1] - b'0') as usize
    } else {
        0
    }
}
