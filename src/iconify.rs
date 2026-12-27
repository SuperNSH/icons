use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

const MAX_ALIAS_DEPTH: usize = 36;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Resolved {
    pub name: String,
    pub body: String,
    #[serde(rename = "viewBox")]
    pub view_box: [f64; 4],
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Layer {
    pub body: Option<String>,
    pub parent: Option<String>,
    pub left: Option<f64>,
    pub top: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub rotate: Option<i64>,
    pub h_flip: Option<bool>,
    pub v_flip: Option<bool>,
    pub hidden: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct IconifySet {
    pub prefix: String,
    pub icons: BTreeMap<String, Layer>,
    pub aliases: BTreeMap<String, Layer>,
    pub left: Option<f64>,
    pub top: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasError(String);

impl fmt::Display for AliasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AliasError {}

impl IconifySet {
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

pub fn resolve_all(set: &IconifySet) -> Result<Vec<Resolved>, AliasError> {
    let mut out: Vec<Resolved> = set
        .icons
        .iter()
        .filter(|(_, icon)| icon.hidden != Some(true))
        .map(|(name, icon)| resolve(set, name, icon, &[]))
        .collect();
    for name in set.aliases.keys() {
        if let Some(resolved) = resolve_name(set, name)? {
            out.push(resolved);
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

pub fn resolve_name(set: &IconifySet, name: &str) -> Result<Option<Resolved>, AliasError> {
    if let Some(icon) = set.icons.get(name) {
        return Ok((icon.hidden != Some(true)).then(|| resolve(set, name, icon, &[])));
    }
    let Some(alias) = set.aliases.get(name).filter(|a| a.hidden != Some(true)) else {
        return Ok(None);
    };
    let mut chain = vec![alias];
    let mut parent = alias.parent.as_deref();
    loop {
        let Some(current) = parent else {
            return Err(AliasError(format!("alias `{name}` has no parent")));
        };
        if let Some(found) = set.icons.get(current) {
            chain.reverse();
            return Ok(Some(resolve(set, name, found, &chain)));
        }
        let Some(next) = set.aliases.get(current) else {
            return Err(AliasError(format!(
                "alias `{name}` names `{current}`, which the set does not have"
            )));
        };
        if chain.len() >= MAX_ALIAS_DEPTH {
            return Err(AliasError(format!(
                "alias `{name}` loops or nests too deep"
            )));
        }
        chain.push(next);
        parent = next.parent.as_deref();
    }
}

fn resolve(set: &IconifySet, name: &str, icon: &Layer, chain: &[&Layer]) -> Resolved {
    let mut view_box = [
        set.left.unwrap_or(0.0),
        set.top.unwrap_or(0.0),
        set.width.unwrap_or(16.0),
        set.height.unwrap_or(16.0),
    ];
    let mut rotate = 0;
    let mut h_flip = false;
    let mut v_flip = false;
    for layer in std::iter::once(icon).chain(chain.iter().copied()) {
        for (at, value) in [layer.left, layer.top, layer.width, layer.height]
            .into_iter()
            .enumerate()
        {
            if let Some(value) = value {
                view_box[at] = value;
            }
        }
        rotate = (rotate + layer.rotate.unwrap_or(0)) % 4;
        h_flip = h_flip != layer.h_flip.unwrap_or(false);
        v_flip = v_flip != layer.v_flip.unwrap_or(false);
    }
    let body = icon.body.clone().unwrap_or_default();
    transform(name, body, view_box, rotate, h_flip, v_flip)
}

fn transform(
    name: &str,
    body: String,
    [mut left, mut top, mut width, mut height]: [f64; 4],
    mut rotate: i64,
    h_flip: bool,
    v_flip: bool,
) -> Resolved {
    let mut steps = Vec::new();
    if h_flip {
        if v_flip {
            rotate += 2;
        } else {
            steps.push(format!("translate({} {})", fmt(left + width), fmt(-top)));
            steps.push("scale(-1 1)".to_owned());
            (top, left) = (0.0, 0.0);
        }
    } else if v_flip {
        steps.push(format!("translate({} {})", fmt(-left), fmt(top + height)));
        steps.push("scale(1 -1)".to_owned());
        (top, left) = (0.0, 0.0);
    }
    match rotate % 4 {
        1 => {
            let c = fmt(height / 2.0 + top);
            steps.insert(0, format!("rotate(90 {c} {c})"));
        }
        2 => steps.insert(
            0,
            format!(
                "rotate(180 {} {})",
                fmt(width / 2.0 + left),
                fmt(height / 2.0 + top)
            ),
        ),
        3 => {
            let c = fmt(width / 2.0 + left);
            steps.insert(0, format!("rotate(-90 {c} {c})"));
        }
        _ => {}
    }
    if rotate % 2 == 1 {
        (left, top) = (top, left);
        (width, height) = (height, width);
    }
    Resolved {
        name: name.to_owned(),
        body: if steps.is_empty() {
            body
        } else {
            format!(r#"<g transform="{}">{body}</g>"#, steps.join(" "))
        },
        view_box: [left, top, width, height],
    }
}

pub fn fmt(value: f64) -> String {
    if value == 0.0 {
        "0".to_owned()
    } else {
        value.to_string()
    }
}

pub fn ts_name(prefix: &str, name: &str) -> String {
    let joined = format!("{prefix}-{name}");
    let mut camel = String::new();
    for (at, word) in joined
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .enumerate()
    {
        let (first, rest) = word.split_at(1);
        if at == 0 {
            camel.push_str(&first.to_ascii_lowercase());
        } else {
            camel.push_str(&first.to_ascii_uppercase());
        }
        camel.push_str(&rest.to_ascii_lowercase());
    }
    if camel.starts_with(|c: char| c.is_ascii_digit()) {
        format!("i{camel}")
    } else {
        camel
    }
}

fn constant(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}

pub fn rust_const(name: &str) -> String {
    let ident = constant(name);
    if ident.is_empty() || ident.starts_with(|c: char| c.is_ascii_digit()) {
        format!("I_{ident}")
    } else {
        ident
    }
}

pub fn rust_name(prefix: &str, name: &str) -> String {
    let ident = constant(&format!("{prefix}-{name}"));
    if ident.starts_with(|c: char| c.is_ascii_digit()) {
        format!("I_{ident}")
    } else {
        ident
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_as_the_tsx_side_and_iconify_do() {
        let set = IconifySet::parse(include_str!("../cli/tests/fixtures/transforms.json"))
            .expect("the fixture");
        let expected: Vec<Resolved> = serde_json::from_str(include_str!(
            "../cli/tests/fixtures/transforms.expected.json"
        ))
        .expect("the expected icons");
        assert_eq!(resolve_all(&set).expect("aliases"), expected);
    }

    #[test]
    fn names_are_the_tsx_side_s() {
        assert_eq!(ts_name("fa7-solid", "arrow-left"), "fa7SolidArrowLeft");
        assert_eq!(ts_name("lucide", "1k"), "lucide1k");
        assert_eq!(rust_name("fa7-solid", "arrow-left"), "FA7_SOLID_ARROW_LEFT");
        assert_eq!(rust_name("4x", "a"), "I_4X_A");
        assert_eq!(rust_const("1k"), "I_1K");
    }

    #[test]
    fn a_broken_alias_is_an_error_that_names_it() {
        let set = IconifySet::parse(
            r#"{"prefix":"x","icons":{},"aliases":{"a":{"parent":"b"},"b":{"parent":"a"}}}"#,
        )
        .expect("a set");
        assert_eq!(
            resolve_name(&set, "a").unwrap_err().to_string(),
            "alias `a` loops or nests too deep"
        );
    }
}
