use crate::{Error, MAX_INPUT};

#[derive(Debug, PartialEq, Eq)]
pub enum Node {
    Text(String),
    Element { tag: String, id: Option<String>, classes: Vec<String>, style: Style, children: Vec<Node> },
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub struct Style {
    pub color: Option<u32>,
    pub size: Option<u32>,
}

pub(crate) fn style(input: &str) -> Result<Style, Error> {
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

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Token<'a> {
    Start(&'a str),
    End(&'a str),
    Text(&'a str),
}

/// Quote-aware scanner. Comments are skipped; unsupported declarations fail closed.
fn next_token<'a>(rest: &mut &'a str) -> Result<Option<Token<'a>>, Error> {
    loop {
        if rest.is_empty() { return Ok(None); }
        if let Some(after) = rest.strip_prefix("<!--") {
            let end = after.find("-->").ok_or(Error::Syntax)?;
            *rest = &after[end+3..];
            continue;
        }
        if let Some(after) = rest.strip_prefix('<') {
            let mut quote = None;
            let mut end = None;
            for (i,c) in after.char_indices() {
                if let Some(q) = quote {
                    if c == q { quote = None; }
                } else if c == '"' || c == '\'' { quote = Some(c); }
                else if c == '>' { end = Some(i); break; }
                else if c == '<' { return Err(Error::Syntax); }
            }
            let end = end.ok_or(Error::Syntax)?;
            let raw = after[..end].trim();
            *rest = &after[end+1..];
            if let Some(close) = raw.strip_prefix('/') { return Ok(Some(Token::End(close.trim()))); }
            return Ok(Some(Token::Start(raw)));
        }
        let end = rest.find('<').unwrap_or(rest.len());
        let raw = &rest[..end];
        *rest = &rest[end..];
        return Ok(Some(Token::Text(raw)));
    }
}

fn safe_char(c: char) -> bool {
    !c.is_control() || matches!(c, '\n' | '\r' | '\t')
}

fn entities(raw: &str) -> Result<String, Error> {
    let mut out = String::new();
    let mut rest = raw;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i+1..];
        let end = after.find(';').ok_or(Error::Unsupported)?;
        if end > 16 { return Err(Error::Unsupported); }
        let name = &after[..end];
        let c = match name {
            "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'',
            "nbsp" => '\u{a0}',
            _ => {
                let (digits, radix) = if let Some(s) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                    (s,16)
                } else if let Some(s) = name.strip_prefix('#') { (s,10) }
                else { return Err(Error::Unsupported); };
                if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) { return Err(Error::Syntax); }
                char::from_u32(u32::from_str_radix(digits,radix).map_err(|_| Error::Syntax)?).ok_or(Error::Syntax)?
            }
        };
        if !safe_char(c) { return Err(Error::Input); }
        out.push(c);
        rest = &after[end+1..];
    }
    out.push_str(rest);
    Ok(out)
}

pub(crate) fn ident(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b,b'-'|b'_'))
}

struct Frame {
    tag: String, id: Option<String>, classes: Vec<String>, style: Style, children: Vec<Node>,
}
impl Frame {
    fn new(tag: String) -> Self {
        Self {tag,id:None,classes:vec![],style:Style::default(),children:vec![]}
    }
    fn node(self) -> Node {
        Node::Element {tag:self.tag,id:self.id,classes:self.classes,style:self.style,children:self.children}
    }
}

fn opening(token: &str) -> Result<Frame, Error> {
    let end = token.find(char::is_whitespace).unwrap_or(token.len());
    let tag = token[..end].to_ascii_lowercase();
    if !matches!(tag.as_str(), "div" | "p" | "h1" | "span" | "strong" | "br") { return Err(Error::Unsupported); }
    let mut frame = Frame::new(tag);
    let mut rest = token[end..].trim_start();
    let mut seen = 0u8;
    while !rest.is_empty() {
        let n = rest.find(|c:char| c=='=' || c.is_whitespace()).ok_or(Error::Syntax)?;
        let name = &rest[..n];
        let flag = match name { "id"=>1, "class"=>2, "style"=>4, _=>return Err(Error::Unsupported) };
        if seen & flag != 0 { return Err(Error::Syntax); }
        seen |= flag;
        rest = rest[n..].trim_start().strip_prefix('=').ok_or(Error::Syntax)?.trim_start();
        let q = rest.chars().next().ok_or(Error::Syntax)?;
        if q != '"' && q != '\'' { return Err(Error::Unsupported); }
        let after = &rest[1..];
        let end = after.find(q).ok_or(Error::Syntax)?;
        let raw = &after[..end];
        match name {
            "id" => { if !ident(raw) { return Err(Error::Syntax); } frame.id = Some(raw.to_owned()); }
            "class" => {
                for item in raw.split_ascii_whitespace() {
                    if !ident(item) || frame.classes.len() >= 16 { return Err(Error::Limit); }
                    frame.classes.push(item.to_owned());
                }
            }
            "style" => frame.style = style(raw)?,
            _ => return Err(Error::Unsupported),
        }
        rest = &after[end+1..];
        if !rest.is_empty() && !rest.starts_with(char::is_whitespace) { return Err(Error::Syntax); }
        rest = rest.trim_start();
    }
    Ok(frame)
}

/// Strict balanced UTF-8 subset. Not an HTML5 error-recovering parser.
pub fn parse(input: &str, limit: usize) -> Result<Vec<Node>, Error> {
    if input.len() > MAX_INPUT { return Err(Error::Limit); }
    if !input.chars().all(safe_char) { return Err(Error::Input); }
    let mut stack = vec![Frame::new(String::new())];
    let mut rest = input;
    let mut count = 0usize;
    while let Some(token) = next_token(&mut rest)? {
        match token {
            Token::End(close) => {
                if stack.len() == 1 { return Err(Error::Syntax); }
                let frame = stack.pop().ok_or(Error::Syntax)?;
                if !frame.tag.eq_ignore_ascii_case(close) { return Err(Error::Syntax); }
                stack.last_mut().ok_or(Error::Syntax)?.children.push(frame.node());
            }
            Token::Start(raw) => {
                count += 1;
                if count > limit || stack.len() > 32 { return Err(Error::Limit); }
                let frame = opening(raw)?;
                if frame.tag == "br" { stack.last_mut().ok_or(Error::Syntax)?.children.push(frame.node()); }
                else { stack.push(frame); }
            }
            Token::Text(raw) => {
                let decoded = entities(raw)?;
                let text = decoded.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
                if !text.is_empty() {
                    count += 1;
                    if count > limit { return Err(Error::Limit); }
                    stack.last_mut().ok_or(Error::Syntax)?.children.push(Node::Text(text));
                }
            }
        }
    }
    if stack.len() != 1 { return Err(Error::Syntax); }
    Ok(stack.pop().ok_or(Error::Syntax)?.children)
}
