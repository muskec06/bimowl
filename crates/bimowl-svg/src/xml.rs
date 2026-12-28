// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! As much XML as an SVG drawing needs.

#[derive(Debug, Default, Clone)]
pub struct Node {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
    /// The text right in it.
    pub text: String,
}

impl Node {
    pub fn get(&self, name: &str) -> Option<&str> {
        let mut all = self.attrs.iter();
        all.find(|a| a.0 == name).map(|a| a.1.as_str())
    }

    pub fn number(&self, name: &str) -> f64 {
        self.get(name).and_then(number).unwrap_or(0.0)
    }

    /// The node with that `id`.
    pub fn find(&self, id: &str) -> Option<&Node> {
        if self.get("id") == Some(id) {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(id))
    }
}

/// `12.5`, `420mm`.
pub fn number(s: &str) -> Option<f64> {
    let s = s.trim();
    let end = s.find(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c)));
    s[..end.unwrap_or(s.len())].parse().ok()
}

fn plain(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|e| *e < 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let code = &rest[1..end];
        let sign = match code {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => {
                let n = code
                    .strip_prefix('#')
                    .and_then(|n| match n.strip_prefix('x') {
                        Some(h) => u32::from_str_radix(h, 16).ok(),
                        None => n.parse().ok(),
                    });
                n.and_then(char::from_u32)
            }
        };
        match sign {
            Some(c) => out.push(c),
            None => out.push_str(&rest[..=end]),
        }
        rest = &rest[end + 1..];
    }
    out + rest
}

/// The root of a document.
pub fn parse(s: &str) -> Result<Node, String> {
    let mut open: Vec<Node> = vec![Node::default()];
    let mut rest = s;
    let bad = |what: &str| format!("not an SVG file: {what}");
    while let Some(i) = rest.find('<') {
        if let Some(top) = open.last_mut() {
            top.text.push_str(&plain(&rest[..i]));
        }
        rest = &rest[i..];
        let skip = |end: &str| rest.find(end).map(|e| e + end.len());
        if rest.starts_with("<!--") || rest.starts_with("<?") || rest.starts_with("<!") {
            let end = match rest {
                r if r.starts_with("<!--") => skip("-->"),
                r if r.starts_with("<?") => skip("?>"),
                _ => skip(">"),
            };
            rest = &rest[end.ok_or_else(|| bad("a comment without an end"))?..];
            continue;
        }
        // the end of the tag, not of a quote
        let mut quote = None;
        let end = rest.char_indices().find(|(_, c)| match quote {
            Some(q) => {
                if *c == q {
                    quote = None;
                }
                false
            }
            None if *c == '"' || *c == '\'' => {
                quote = Some(*c);
                false
            }
            None => *c == '>',
        });
        let end = end.ok_or_else(|| bad("a tag without an end"))?.0;
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        if tag.starts_with('/') {
            let done = open.pop().filter(|_| !open.is_empty());
            let done = done.ok_or_else(|| bad("a tag closed twice"))?;
            if let Some(top) = open.last_mut() {
                top.children.push(done);
            }
            continue;
        }
        let (tag, alone) = match tag.strip_suffix('/') {
            Some(t) => (t, true),
            None => (tag, false),
        };
        let cut = tag.find(char::is_whitespace).unwrap_or(tag.len());
        let mut node = Node {
            tag: tag[..cut].to_string(),
            ..Node::default()
        };
        let mut more = tag[cut..].trim_start();
        while let Some(eq) = more.find('=') {
            let name = more[..eq].trim().to_string();
            let value = more[eq + 1..].trim_start();
            let q = value.chars().next().filter(|c| *c == '"' || *c == '\'');
            let q = q.ok_or_else(|| bad("a value without quotes"))?;
            let end = value[1..]
                .find(q)
                .ok_or_else(|| bad("a quote without an end"))?;
            node.attrs.push((name, plain(&value[1..=end])));
            more = value[end + 2..].trim_start();
        }
        match (alone, open.last_mut()) {
            (true, Some(top)) => top.children.push(node),
            _ => open.push(node),
        }
        if open.len() > 200 {
            return Err(bad("too deep"));
        }
    }
    let top = open.swap_remove(0);
    let mut roots = top.children.into_iter().filter(|n| n.tag == "svg");
    match (open.is_empty(), roots.next()) {
        (true, Some(root)) => Ok(root),
        _ => Err(bad("no whole <svg>")),
    }
}
