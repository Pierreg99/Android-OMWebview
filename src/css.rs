//! Bounded stylesheet subset: single tag, class or ID selectors; source order and specificity.
use crate::{html::{ident, style, Style}, Error, Node};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selector { Tag(String), Class(String), Id(String) }

impl Selector {
    pub fn parse(raw: &str) -> Result<Self, Error> {
        let s = raw.trim();
        let (kind, name) = if let Some(s)=s.strip_prefix('.') {(1,s)}
            else if let Some(s)=s.strip_prefix('#') {(2,s)} else {(0,s)};
        if !ident(name) { return Err(Error::Unsupported); }
        Ok(match kind { 1=>Self::Class(name.into()),2=>Self::Id(name.into()),_=>Self::Tag(name.to_ascii_lowercase()) })
    }
    pub fn matches(&self, node: &Node) -> bool {
        let Node::Element {tag,id,classes,..}=node else {return false;};
        match self { Self::Tag(s)=>tag==s, Self::Class(s)=>classes.contains(s), Self::Id(s)=>id.as_ref()==Some(s) }
    }
    fn specificity(&self)->u8 {match self {Self::Tag(_)=>1,Self::Class(_)=>2,Self::Id(_)=>3}}
}
#[derive(Debug)]
pub struct Rule { selector: Selector, style: Style }
pub fn parse_stylesheet(css:&str)->Result<Vec<Rule>,Error> {
    if css.len()>8192 {return Err(Error::Limit);}
    let mut rest=css.trim();
    let mut rules=vec![];
    while !rest.is_empty() {
        if rules.len()>=64 {return Err(Error::Limit);}
        let (selector,after)=rest.split_once('{').ok_or(Error::Syntax)?;
        let (declarations,next)=after.split_once('}').ok_or(Error::Syntax)?;
        rules.push(Rule{selector:Selector::parse(selector)?,style:style(declarations)?});
        rest=next.trim();
    }
    Ok(rules)
}
pub(crate) fn apply(nodes:&mut [Node],rules:&[Rule]) {
    for node in nodes {
        let mut computed=Style::default();
        let (mut color_rank,mut size_rank)=(0,0);
        for rule in rules.iter().filter(|r| r.selector.matches(node)) {
            let rank=rule.selector.specificity();
            if rule.style.color.is_some() && rank>=color_rank {computed.color=rule.style.color;color_rank=rank;}
            if rule.style.size.is_some() && rank>=size_rank {computed.size=rule.style.size;size_rank=rank;}
        }
        if let Node::Element{style,children,..}=node {
            style.color=style.color.or(computed.color);
            style.size=style.size.or(computed.size);
            apply(children,rules);
        }
    }
}
/// Iterative pre-order query with a bounded result set. No DOM mutation.
pub fn query<'a>(nodes:&'a [Node],selector:&Selector)->Vec<&'a Node> {
    let mut stack:Vec<_>=nodes.iter().rev().collect();
    let mut result=vec![];
    let mut visited=0;
    while let Some(node)=stack.pop() {
        visited+=1;
        if visited>4096 {break;}
        if selector.matches(node) {result.push(node);}
        if let Node::Element{children,..}=node {stack.extend(children.iter().rev());}
    }
    result
}
