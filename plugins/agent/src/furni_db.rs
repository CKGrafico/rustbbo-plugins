use std::collections::{BTreeMap, BTreeSet};

const DATA: &str = include_str!("furni_index.tsv");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub code: &'static str,
    pub desc: &'static str,
    pub colors: &'static str,
    pub tags: &'static str,
    pub size: &'static str,
    pub rotations: &'static str,
    pub variants: &'static str,
}

fn code_of(line: &str) -> &str {
    line.split('\t').next().unwrap_or_default()
}

fn parse(line: &'static str) -> Entry {
    let mut parts = line.split('\t');
    let code = parts.next().unwrap_or_default();
    let desc = parts.next().unwrap_or_default();
    let colors = parts.next().unwrap_or_default();
    let tags = parts.next().unwrap_or_default();
    let size = parts.next().unwrap_or_default();
    let rotations = parts.next().unwrap_or_default();
    let variants = parts.next().unwrap_or_default();
    Entry { code, desc, colors, tags, size, rotations, variants }
}

fn listed(csv: &str) -> String {
    csv.split(',').filter(|item| !item.is_empty()).collect::<Vec<_>>().join(", ")
}

fn variant_label(key: &str) -> String {
    let (word, rest) = if let Some(rest) = key.strip_prefix('s') {
        ("state", rest)
    } else if let Some(rest) = key.strip_prefix('r') {
        ("rotation", rest)
    } else {
        return key.to_owned();
    };
    if !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit()) { format!("{word} {rest}") } else { key.to_owned() }
}

impl Entry {
    pub fn brief(&self) -> String {
        if self.tags.is_empty() { self.desc.to_owned() } else { format!("{} | tags: {}", self.desc, listed(self.tags)) }
    }

    pub fn detail(&self) -> String {
        let mut parts = vec![self.desc.to_owned()];
        if !self.colors.is_empty() {
            parts.push(format!("colors: {}", listed(self.colors)));
        }
        if !self.tags.is_empty() {
            parts.push(format!("tags: {}", listed(self.tags)));
        }
        if !self.size.is_empty() {
            parts.push(format!("size: {}", self.size));
        }
        if !self.rotations.is_empty() {
            parts.push(format!("rotations: {}", listed(self.rotations)));
        }
        if !self.variants.is_empty() {
            let variants: Vec<String> = self
                .variants
                .split('|')
                .filter_map(|item| {
                    let (key, desc) = item.split_once('=')?;
                    Some(format!("{}: {desc}", variant_label(key)))
                })
                .collect();
            if !variants.is_empty() {
                parts.push(format!("states and rotations: {}", variants.join("; ")));
            }
        }
        parts.join(" | ")
    }
}

pub fn find(code: &str) -> Option<Entry> {
    let code = code.trim();
    if code.is_empty() {
        return None;
    }
    DATA.lines().find(|line| code_of(line) == code).map(parse)
}

pub fn notes<'a>(codes: impl IntoIterator<Item = &'a str>) -> BTreeMap<&'a str, String> {
    let wanted: BTreeSet<&'a str> = codes.into_iter().map(str::trim).filter(|code| !code.is_empty()).collect();
    let mut found = BTreeMap::new();
    if wanted.is_empty() {
        return found;
    }
    for line in DATA.lines() {
        let Some(&original) = wanted.get(code_of(line)) else {
            continue;
        };
        found.insert(original, parse(line).brief());
        if found.len() == wanted.len() {
            break;
        }
    }
    found
}
