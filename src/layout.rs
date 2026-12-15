use crate::{Error, Node, MAX_OUTPUT};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Profile { Nano, Eco, Balanced, Ultra, Secure, Developer }

impl TryFrom<u32> for Profile {
    type Error = Error;
    fn try_from(value: u32) -> Result<Self, Error> {
        match value {
            0 => Ok(Self::Nano), 1 => Ok(Self::Eco), 2 => Ok(Self::Balanced),
            3 => Ok(Self::Ultra), 4 => Ok(Self::Secure), 5 => Ok(Self::Developer),
            _ => Err(Error::Profile),
        }
    }
}
impl Profile {
    pub fn node_limit(self) -> usize {
        match self { Self::Nano => 128, Self::Eco | Self::Secure => 256,
            Self::Balanced => 512, Self::Ultra | Self::Developer => 1024 }
    }
}

struct Layout {
    width: u32,
    y: u32,
    output: String,
}

impl Layout {
    fn walk(&mut self, nodes: &[Node], size: u32, color: u32) -> Result<(), Error> {
        for node in nodes {
            match node {
                Node::Text(text) => {
                    // Monospace approximation; exact shaping is a future milestone.
                    let columns = ((self.width - 24) / ((size * 7 / 10).max(1))).max(1) as usize;
                    let chars: Vec<char> = text.chars().collect();
                    for chunk in chars.chunks(columns) {
                        let line: String = chunk.iter().collect();
                        self.y += size + 8;
                        writeln!(self.output, "T\t12\t{}\t{}\t{:06x}\t{}", self.y, size, color, line)
                            .map_err(|_| Error::Limit)?;
                        if self.output.len() > MAX_OUTPUT || self.y > 100_000 {
                            return Err(Error::Limit);
                        }
                    }
                }
                Node::Element { tag, style, children, .. } => {
                    let child_size = style.size.unwrap_or(if tag == "h1" { 28 } else { size });
                    if tag == "br" { self.y += size + 8; }
                    self.walk(children, child_size, style.color.unwrap_or(color))?;
                    if matches!(tag.as_str(), "p" | "div" | "h1") { self.y += 8; }
                    if self.y > 100_000 { return Err(Error::Limit); }
                }
            }
        }
        Ok(())
    }
}

/// Display protocol v1: header then tab-separated text paint commands.
pub fn display_list(nodes: &[Node], width: u32, profile: Profile) -> Result<String, Error> {
    if !(64..=4096).contains(&width) { return Err(Error::Width); }
    let mut layout = Layout { width, y: 8, output: format!("OMDL1\t{}\n", profile as u32) };
    layout.walk(nodes, 16, 0x18283a)?;
    Ok(layout.output)
}
