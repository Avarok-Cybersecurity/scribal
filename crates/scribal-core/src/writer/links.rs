//! Anchors and images: inline, reference and automatic links, and the reference list.

use super::{attr, Force, Writer};
use crate::error::Result;
use crate::text::escape::escape_md;
use crate::text::urljoin::urljoin;
use crate::tokenizer::Attr;

/// A link or image waiting for its reference definition.
#[derive(Clone, Debug)]
pub struct Anchor {
    /// The `href` (or `src`) attribute as written; references are shared by this value.
    pub raw: String,
    pub href: String,
    pub title: Option<String>,
    pub count: usize,
    /// How many writes had happened when the reference was made; the definition is listed
    /// only once more output has followed it.
    pub outcount: usize,
}

/// A link whose end tag has not been seen yet.
#[derive(Clone, Debug)]
pub struct OpenLink {
    pub href: String,
    pub title: Option<String>,
}

/// How an image was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ImageForm {
    /// As an `<img>` tag (`images_as_html`, or `images_with_size` with a size).
    Html,
    /// As Markdown, alt text, or not at all.
    Other,
}

impl Writer {
    pub(crate) fn anchor_tag(&mut self, attrs: &[Attr<'_>], start: bool) -> Result<()> {
        if self.s.ignore_links {
            return Ok(());
        }
        if start {
            let href = attr(attrs, "href").flatten();
            let link = href.filter(|h| {
                !(self.s.skip_internal_links && h.starts_with('#'))
                    && !(self.s.ignore_mailto_links && h.starts_with("mailto:"))
            });
            match link {
                Some(h) => {
                    let title = attr(attrs, "title").flatten().map(str::to_owned);
                    self.astack.push(Some(OpenLink {
                        href: h.to_owned(),
                        title,
                    }));
                    self.maybe_automatic_link = Some(h.to_owned());
                    self.empty_link = true;
                }
                None => self.astack.push(None),
            }
            return Ok(());
        }
        let Some(Some(a)) = self.astack.pop() else {
            return Ok(());
        };
        if self.maybe_automatic_link.is_some() {
            if !self.empty_link {
                self.maybe_automatic_link = None;
                return Ok(());
            }
            self.open_pending_link();
        }
        // html2text wraps the raw href in <...> before joining it to baseurl.
        let href = if self.s.protect_links {
            format!("<{}>", a.href)
        } else {
            a.href.clone()
        };
        let url = urljoin(&self.s.baseurl, &href)?;
        if self.s.inline_links {
            let mut text = String::from("](");
            text.push_str(&escape_md(&url));
            if let Some(t) = a
                .title
                .as_deref()
                .filter(|t| !crate::text::chars::lstrip(t).is_empty())
            {
                text.push_str(&format!(" \"{}\"", escape_md(t)));
            }
            text.push(')');
            self.p_p = 0;
            self.o(&text, false, Force::No);
        } else {
            let n = self.reference(&href, url, a.title);
            self.o(&format!("][{n}]"), false, Force::No);
        }
        Ok(())
    }

    /// Number for a reference, reusing the number of a pending one with the same `raw` value
    /// (the attribute before joining to `baseurl`, with `protect_links` brackets) and title.
    /// `href` is what the definition line shows.
    fn reference(&mut self, raw: &str, href: String, title: Option<String>) -> usize {
        let key = (raw.to_owned(), title);
        if let Some(&i) = self.ref_index.get(&key) {
            return self.refs[i].count;
        }
        self.acount += 1;
        let count = self.acount;
        let title = key.1.clone();
        self.ref_index.insert(key, self.refs.len());
        self.refs.push(Anchor {
            raw: raw.to_owned(),
            href,
            title,
            count,
            outcount: self.outcount,
        });
        count
    }

    /// Write the pending reference definitions (`end`: at the end of the document).
    pub(crate) fn write_refs(&mut self, end: bool) {
        if end {
            self.out("\n");
        }
        let (ready, waiting): (Vec<Anchor>, Vec<Anchor>) = std::mem::take(&mut self.refs)
            .into_iter()
            .partition(|a| self.outcount > a.outcount);
        self.ref_index = waiting
            .iter()
            .enumerate()
            .map(|(i, a)| ((a.raw.clone(), a.title.clone()), i))
            .collect();
        self.refs = waiting;
        let printed = !ready.is_empty();
        for a in ready {
            self.out(&format!("   [{}]: {}", a.count, a.href));
            if let Some(t) = &a.title {
                self.out(&format!(" ({t})"));
            }
            self.out("\n");
        }
        if printed {
            self.out("\n");
        }
    }

    pub(crate) fn image(&mut self, attrs: &[Attr<'_>]) -> Result<ImageForm> {
        let Some(src) = attr(attrs, "src").flatten() else {
            return Ok(ImageForm::Other);
        };
        if self.s.ignore_images {
            return Ok(ImageForm::Other);
        }
        let alt = match attr(attrs, "alt").flatten().filter(|a| !a.is_empty()) {
            Some(a) => a.to_owned(),
            None => self.s.default_image_alt.clone(),
        };
        // A width or height attribute selects the HTML form even without a value.
        let sized = attr(attrs, "width").is_some() || attr(attrs, "height").is_some();
        let width = attr(attrs, "width").flatten();
        let height = attr(attrs, "height").flatten();
        if self.s.images_as_html || (self.s.images_with_size && sized) {
            self.o(&format!("<img src='{src}' "), false, Force::No);
            if let Some(w) = width {
                self.o(&format!("width='{w}' "), false, Force::No);
            }
            if let Some(h) = height {
                self.o(&format!("height='{h}' "), false, Force::No);
            }
            if !alt.is_empty() {
                self.o(&format!("alt='{alt}' "), false, Force::No);
            }
            self.o("/>", false, Force::No);
            return Ok(ImageForm::Html);
        }
        if self.s.images_to_alt {
            // Alt text equal to the link's absolute href makes an automatic link, whatever
            // `use_automatic_links` says (observed behaviour).
            let text = escape_md(&alt);
            if !self.automatic_link_text(&text, false) {
                self.o(&text, false, Force::No);
            }
            return Ok(ImageForm::Other);
        }
        self.open_pending_link();
        self.o(&format!("![{}]", escape_md(&alt)), false, Force::No);
        let href = urljoin(&self.s.baseurl, src)?;
        if self.s.inline_links {
            self.o(&format!("({})", escape_md(&href)), false, Force::No);
        } else {
            let title = attr(attrs, "title").flatten().map(str::to_owned);
            let n = self.reference(src, href, title);
            self.o(&format!("[{n}]"), false, Force::No);
        }
        Ok(ImageForm::Other)
    }
}
