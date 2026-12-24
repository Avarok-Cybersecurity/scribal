//! A port of CPython 3.13.3's `textwrap.TextWrapper.wrap` (PSF-2.0) for the configuration the
//! wrapping pass uses: `break_long_words=False`, no initial indent, every other option at its
//! default (tabs expanded to 8, whitespace replaced, hyphen breaks, whitespace dropped).

use crate::error::{Error, ErrorKind, Result};
use crate::text::chars::{is_decimal, is_space, is_word};

/// `str.expandtabs(8)` followed by `translate(unicode_whitespace_trans)`.
fn munge(text: &str) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    let mut col = 0usize;
    for c in text.chars() {
        match c {
            '\t' => {
                let n = 8 - col % 8;
                out.extend(std::iter::repeat_n(' ', n));
                col += n;
            }
            '\n' | '\r' => {
                out.push(' ');
                col = 0;
            }
            '\x0b' | '\x0c' => {
                out.push(' ');
                col += 1;
            }
            _ => {
                out.push(c);
                col += 1;
            }
        }
    }
    out
}

#[inline]
fn letter(c: Option<&char>) -> bool {
    c.is_some_and(|&c| is_word(c) && !is_decimal(c))
}

#[inline]
fn word_punct(c: char) -> bool {
    is_word(c) || matches!(c, '!' | '"' | '\'' | '&' | '.' | ',' | '?')
}

/// `-{2,}(?=\w)` at `p`: the end of the dash run when it matches.
fn em_dash_end(t: &[char], p: usize) -> Option<usize> {
    let n = t[p..].iter().take_while(|&&c| c == '-').count();
    (n >= 2 && t.get(p + n).is_some_and(|&c| is_word(c))).then_some(p + n)
}

/// One match of `TextWrapper.wordsep_re` at `p` (the text has only ' ' as whitespace).
fn chunk_end(t: &[char], p: usize) -> usize {
    if t[p] == ' ' {
        return p + t[p..].iter().take_while(|&&c| c == ' ').count();
    }
    if p > 0 && word_punct(t[p - 1]) {
        if let Some(end) = em_dash_end(t, p) {
            return end;
        }
    }
    let mut e = p + 1;
    loop {
        if t.get(e) == Some(&'-') {
            let two = e >= 2 && letter(t.get(e - 2)) && letter(t.get(e - 1));
            let alt = e >= 3 && letter(t.get(e - 3)) && t[e - 2] == '-' && letter(t.get(e - 1));
            let ahead = letter(t.get(e + 1))
                && (letter(t.get(e + 2)) || (t.get(e + 2) == Some(&'-') && letter(t.get(e + 3))));
            if (two || alt) && ahead {
                return e + 1;
            }
        }
        if e == t.len() || t[e] == ' ' {
            return e;
        }
        if word_punct(t[e - 1]) && em_dash_end(t, e).is_some() {
            return e;
        }
        e += 1;
    }
}

fn blank(chunk: &[char]) -> bool {
    chunk.iter().all(|&c| is_space(c))
}

/// `textwrap.wrap(text, width, break_long_words=False, subsequent_indent=indent)`.
pub fn wrap(text: &str, width: i64, indent: &str) -> Result<Vec<String>> {
    let t = munge(text);
    let mut chunks: Vec<&[char]> = Vec::new();
    let mut p = 0;
    while p < t.len() {
        let e = chunk_end(&t, p);
        chunks.push(&t[p..e]);
        p = e;
    }
    if width <= 0 {
        return Err(Error::new(
            ErrorKind::Value,
            format!("invalid width {width} (must be > 0)"),
        ));
    }
    let indent_len = indent.chars().count() as i64;
    chunks.reverse();
    let mut lines = Vec::new();
    while !chunks.is_empty() {
        let mut cur: Vec<&[char]> = Vec::new();
        let mut cur_len: i64 = 0;
        let (prefix, w) = if lines.is_empty() {
            ("", width)
        } else {
            (indent, width - indent_len)
        };
        if !lines.is_empty() && blank(chunks[chunks.len() - 1]) {
            chunks.pop();
        }
        while let Some(&last) = chunks.last() {
            let l = last.len() as i64;
            if cur_len + l <= w {
                cur.push(last);
                chunks.pop();
                cur_len += l;
            } else {
                break;
            }
        }
        if let Some(&last) = chunks.last() {
            if last.len() as i64 > w && cur.is_empty() {
                cur.push(last);
                chunks.pop();
            }
        }
        if cur.last().is_some_and(|c| blank(c)) {
            cur.pop();
        }
        if !cur.is_empty() {
            let mut line = String::from(prefix);
            for c in cur {
                line.extend(c.iter());
            }
            lines.push(line);
        }
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(text: &str, width: i64) -> Vec<String> {
        wrap(text, width, "").unwrap()
    }

    #[test]
    fn wraps_like_textwrap() {
        assert_eq!(w("aaaa bbbb cccc", 10), ["aaaa bbbb", "cccc"]);
        assert_eq!(
            w("xxxxxxxxxxxxxxxxxxxx-yyyyy w0 w1 w2", 15),
            ["xxxxxxxxxxxxxxxxxxxx-", "yyyyy w0 w1 w2"]
        );
        assert_eq!(w(" \tx", 10), ["        x"]);
        assert_eq!(w(" ", 10), Vec::<String>::new());
        assert_eq!(
            w("Look, goof-ball -- use the -b option!", 6),
            ["Look,", "goof-", "ball", "-- use", "the -b", "option!"]
        );
        let t = munge("a--b x--y -- z a-b-c-d ab-cd e1-f 中-文 x---y");
        let mut chunks = Vec::new();
        let mut p = 0;
        while p < t.len() {
            let e = chunk_end(&t, p);
            chunks.push(t[p..e].iter().collect::<String>());
            p = e;
        }
        let want = "a|--|b| |x|--|y| |--| |z| |a-b-|c-d| |ab-|cd| |e1-f| |中-文| |x|---|y";
        assert_eq!(chunks.join("|"), want);
        assert!(wrap("a", 0, "").is_err());
    }
}
