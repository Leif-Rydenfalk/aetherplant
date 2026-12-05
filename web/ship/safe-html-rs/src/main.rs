//! aether-safe-html — Zero-dependency Safe Rust HTML Sanitizer & Renderer for music.ce-net.com
//! Reads untrusted community HTML from stdin and emits strictly allowlisted, XSS-free safe HTML to stdout.
//! Strips <script>, <iframe>, <object>, <embed>, <form>, <meta>, <link>, <base>, <style>,
//! all on* event attributes, and any javascript:/vbscript:/data:text/html URLs.

use std::io::{self, Read, Write};

const ALLOWED_TAGS: &[&str] = &[
    "h1", "h2", "h3", "h4", "h5", "h6", "p", "br", "hr", "div", "span", "section", "article",
    "header", "footer", "main", "aside", "nav", "strong", "b", "em", "i", "u", "s", "code",
    "pre", "blockquote", "ul", "ol", "li", "table", "thead", "tbody", "tr", "th", "td",
    "a", "img", "audio", "source", "figure", "figcaption", "details", "summary", "badge", "small",
];

const DROP_BODY_TAGS: &[&str] = &["script", "style", "iframe", "object", "embed", "noscript", "template", "svg", "math"];

const ALLOWED_ATTRS: &[&str] = &[
    "href", "src", "alt", "title", "class", "id", "controls", "preload", "type", "width", "height", "open",
];

fn is_safe_url(val: &str) -> bool {
    let v = val.trim().to_ascii_lowercase();
    if v.is_empty() { return true; }
    if v.starts_with('#') || v.starts_with('/') || v.starts_with("samples/") { return true; }
    if v.starts_with("https://") || v.starts_with("http://") { return true; }
    false
}

fn escape_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn escape_attr(s: &str) -> String {
    escape_text(s).replace('\'', "&#39;")
}

fn parse_attrs(raw: &str) -> Vec<(String, String)> {
    let bytes = raw.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut attrs = Vec::new();
    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() { i += 1; }
        if i >= len { break; }
        let start = i;
        while i < len && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' && bytes[i] != b'/' {
            i += 1;
        }
        let name = raw[start..i].to_ascii_lowercase();
        while i < len && bytes[i].is_ascii_whitespace() { i += 1; }
        let mut val = String::new();
        if i < len && bytes[i] == b'=' {
            i += 1;
            while i < len && bytes[i].is_ascii_whitespace() { i += 1; }
            if i < len && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let q = bytes[i];
                i += 1;
                let vs = i;
                while i < len && bytes[i] != q { i += 1; }
                val = raw[vs..i].to_string();
                if i < len { i += 1; }
            } else {
                let vs = i;
                while i < len && !bytes[i].is_ascii_whitespace() { i += 1; }
                val = raw[vs..i].to_string();
            }
        }
        if !name.is_empty() { attrs.push((name, val)); }
    }
    attrs
}

fn sanitize_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 256);
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut i = 0;
    let mut drop_until: Option<String> = None;

    while i < n {
        if chars[i] == '<' {
            // Find matching '>'
            let mut j = i + 1;
            while j < n && chars[j] != '>' { j += 1; }
            if j >= n {
                if drop_until.is_none() { out.push_str(&escape_text(&chars[i..].iter().collect::<String>())); }
                break;
            }
            let inner: String = chars[i + 1..j].iter().collect();
            let trimmed = inner.trim();
            i = j + 1;

            if trimmed.starts_with('!') || trimmed.starts_with('?') {
                continue; // Drop comments, doctypes, XML processing instructions
            }

            let is_close = trimmed.starts_with('/');
            let body = if is_close { trimmed[1..].trim() } else { trimmed };
            let self_close = !is_close && body.ends_with('/');
            let body_clean = if self_close { body[..body.len() - 1].trim() } else { body };

            let mut parts = body_clean.splitn(2, |c: char| c.is_ascii_whitespace());
            let tag = parts.next().unwrap_or("").to_ascii_lowercase();
            let rest = parts.next().unwrap_or("");

            if let Some(ref wait_tag) = drop_until {
                if is_close && &tag == wait_tag {
                    drop_until = None;
                }
                continue;
            }

            if !is_close && DROP_BODY_TAGS.contains(&tag.as_str()) {
                if !self_close { drop_until = Some(tag); }
                continue;
            }

            if !ALLOWED_TAGS.contains(&tag.as_str()) {
                continue;
            }

            if is_close {
                out.push_str("</");
                out.push_str(&tag);
                out.push('>');
            } else {
                out.push('<');
                out.push_str(&tag);
                for (aname, aval) in parse_attrs(rest) {
                    if aname.starts_with("on") || !ALLOWED_ATTRS.contains(&aname.as_str()) {
                        continue;
                    }
                    if (aname == "href" || aname == "src") && !is_safe_url(&aval) {
                        continue;
                    }
                    out.push(' ');
                    out.push_str(&aname);
                    out.push_str("=\"");
                    out.push_str(&escape_attr(&aval));
                    out.push('"');
                }
                if tag == "a" {
                    out.push_str(" rel=\"noopener noreferrer nofollow\" target=\"_blank\"");
                }
                if self_close || tag == "br" || tag == "hr" || tag == "img" {
                    out.push_str(" />");
                } else {
                    out.push('>');
                }
            }
        } else {
            let start = i;
            while i < n && chars[i] != '<' { i += 1; }
            if drop_until.is_none() {
                let text: String = chars[start..i].iter().collect();
                out.push_str(&escape_text(&text));
            }
        }
    }
    out
}

fn main() {
    let mut input = String::new();
    let _ = io::stdin().read_to_string(&mut input);
    // Cap input size safely at 512 KB
    if input.len() > 512 * 1024 {
        input.truncate(512 * 1024);
    }
    let clean = sanitize_html(&input);
    let _ = io::stdout().write_all(clean.as_bytes());
}
