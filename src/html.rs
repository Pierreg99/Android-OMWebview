use crate::{Error, MAX_INPUT};

#[derive(Debug, PartialEq, Eq)]
pub enum Node {
    Text(String),
    Element { tag: String, style: Style, children: Vec<Node> },
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Style {
    pub color: Option<u32>,
    pub size: Option<u32>,
}

fn style(input: &str) -> Result<Style, Error> {
    let mut result = Style::default();
    for declaration in input.split(';').filter(|s| !s.trim().is_empty()) {
        let (key, value) = declaration.split_once(':').ok_or(Error::Syntax)?;
        match key.trim() {
            "color" => {
                let hex = value.trim().strip_prefix('#').ok_or(Error::Unsupported)?;
                if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(Error::Syntax);
                }
                result.color = Some(u32::from_str_radix(hex, 16).map_err(|_| Error::Syntax)?);
            }
            "font-size" => {
                let size = value.trim().strip_suffix("px").ok_or(Error::Unsupported)?
                    .parse::<u32>().map_err(|_| Error::Syntax)?;
                if !(10..=48).contains(&size) { return Err(Error::Limit); }
                result.size = Some(size);
            }
            _ => return Err(Error::Unsupported),
        }
    }
    Ok(result)
}

fn opening(token: &str) -> Result<(String, Style), Error> {
    let (tag, css) = match token.split_once(' ') {
        None => (token, Style::default()),
        Some((tag, attr)) => {
            let raw = attr.trim().strip_prefix("style=\"")
                .and_then(|s| s.strip_suffix('"')).ok_or(Error::Unsupported)?;
            (tag, style(raw)?)
        }
    };
    if !matches!(tag, "div" | "p" | "h1" | "span" | "strong" | "br") {
        return Err(Error::Unsupported);
    }
    Ok((tag.to_owned(), css))
}

/// Strict, balanced, ASCII-only HTML subset. Unknown tags/attributes fail closed.
pub fn parse(input: &str, limit: usize) -> Result<Vec<Node>, Error> {
    if input.len() > MAX_INPUT { return Err(Error::Limit); }
    if !input.bytes().all(|b| b.is_ascii_graphic() || matches!(b, b' ' | b'\n' | b'\r' | b'\t')) {
        return Err(Error::Input);
    }
    let mut stack: Vec<(String, Style, Vec<Node>)> =
        vec![(String::new(), Style::default(), Vec::new())];
    let mut rest = input;
    let mut count = 0usize;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('<') {
            let end = after.find('>').ok_or(Error::Syntax)?;
            let token = &after[..end];
            rest = &after[end + 1..];
            if let Some(close) = token.strip_prefix('/') {
                if stack.len() == 1 { return Err(Error::Syntax); }
                let (tag, style, children) = stack.pop().ok_or(Error::Syntax)?;
                if tag != close { return Err(Error::Syntax); }
                stack.last_mut().ok_or(Error::Syntax)?.2.push(Node::Element { tag, style, children });
            } else {
                count += 1;
                if count > limit || stack.len() > 32 { return Err(Error::Limit); }
                let (tag, style) = opening(token)?;
                if tag == "br" {
                    stack.last_mut().ok_or(Error::Syntax)?.2.push(Node::Element { tag, style, children: vec![] });
                } else {
                    stack.push((tag, style, Vec::new()));
                }
            }
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            let raw = &rest[..end];
            rest = &rest[end..];
            if raw.contains('&') { return Err(Error::Unsupported); }
            let value = raw.split_whitespace().collect::<Vec<_>>().join(" ");
            if !value.is_empty() {
                count += 1;
                if count > limit { return Err(Error::Limit); }
                stack.last_mut().ok_or(Error::Syntax)?.2.push(Node::Text(value));
            }
        }
    }
    if stack.len() != 1 { return Err(Error::Syntax); }
    Ok(stack.pop().ok_or(Error::Syntax)?.2)
}
