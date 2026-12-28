use std::collections::HashMap;
use std::fmt::Write as _;

use roxmltree::{Document, Node, NodeId};

const HORIZON: f32 = 60.0;
const MAX_INSTANCES: usize = 4096;

pub(crate) fn is_animated(markup: &str) -> bool {
    ["<animate", "<set "].iter().any(|tag| markup.contains(tag))
}

#[derive(Debug)]
enum Begin {
    At(f32),
    Sync {
        id: String,
        at_end: bool,
        offset: f32,
    },
}

#[derive(Debug, PartialEq)]
enum Mode {
    Linear,
    Spline,
    Discrete,
}

#[derive(Debug)]
struct Animation {
    node: NodeId,
    target: NodeId,
    id: Option<String>,
    attribute: String,
    transform: Option<String>,
    set: bool,
    begins: Vec<Begin>,
    dur: Option<f32>,
    repeat: f32,
    freeze: bool,
    values: Vec<String>,
    to_only: bool,
    key_times: Vec<f32>,
    splines: Vec<[f32; 4]>,
    mode: Mode,
    additive: bool,
}

impl Animation {
    fn active(&self) -> Option<f32> {
        let total = self.dur? * self.repeat;
        total.is_finite().then_some(total)
    }
}

#[derive(Debug)]
pub(crate) struct Motion {
    source: String,
    animations: Vec<Animation>,
    instances: Vec<Vec<f32>>,
    cyclic: Vec<bool>,
    period: Option<(f32, f32)>,
}

impl Motion {
    pub(crate) fn parse(markup: &str) -> Option<Self> {
        if !is_animated(markup) {
            return None;
        }
        let doc = Document::parse(markup).ok()?;
        let animations: Vec<Animation> = doc.descendants().filter_map(animation).collect();
        if animations.is_empty() {
            return None;
        }
        let instances = schedule(&animations);
        let cyclic = cycles(&animations);
        let period = period(&instances, &cyclic);
        Some(Self {
            source: markup.to_owned(),
            animations,
            instances,
            cyclic,
            period,
        })
    }

    pub(crate) fn end(&self) -> Option<f32> {
        let mut end = 0.0_f32;
        for (at, animation) in self.animations.iter().enumerate() {
            if self.cyclic[at] || !animation.repeat.is_finite() {
                return None;
            }
            for begin in &self.instances[at] {
                end = end.max(begin + animation.active().unwrap_or(0.0));
            }
        }
        Some(end)
    }

    pub(crate) fn still_time(&self) -> f32 {
        if let Some(end) = self.end() {
            return end;
        }
        let finite = self
            .animations
            .iter()
            .enumerate()
            .filter(|(at, a)| !self.cyclic[*at] && a.repeat.is_finite())
            .filter_map(|(at, a)| Some(self.instances[at].first()? + a.active().unwrap_or(0.0)))
            .fold(0.0_f32, f32::max);
        let looping = self
            .animations
            .iter()
            .enumerate()
            .filter(|(at, a)| self.cyclic[*at] || !a.repeat.is_finite())
            .filter_map(|(at, a)| Some(self.instances[at].first()? + a.dur? * 0.5))
            .fold(0.0_f32, f32::max);
        finite.max(looping)
    }

    pub(crate) fn frame(&self, time: f32) -> String {
        let Ok(doc) = Document::parse(&self.source) else {
            return self.source.clone();
        };
        let mut live: Vec<(f32, usize)> = (0..self.animations.len())
            .filter_map(|at| {
                let time = self.local(at, time);
                let begin = self.instances[at]
                    .iter()
                    .rev()
                    .find(|b| **b <= time + 1e-4)?;
                Some((*begin, at))
            })
            .collect();
        live.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut changed: HashMap<(NodeId, &str), String> = HashMap::new();
        for (begin, at) in live {
            let animation = &self.animations[at];
            let Some(progress) = progress(animation, self.local(at, time) - begin) else {
                continue;
            };
            let Some(target) = doc.get_node(animation.target) else {
                continue;
            };
            let name = animation.attribute.as_str();
            let under = changed
                .get(&(animation.target, name))
                .cloned()
                .or_else(|| base(target, name));
            let value = value(animation, progress, under.as_deref());
            let value = match (&animation.transform, under) {
                (Some(kind), under) => {
                    let step = format!("{kind}({value})");
                    match under {
                        Some(under) if animation.additive => format!("{under} {step}"),
                        _ => step,
                    }
                }
                (None, Some(under)) if animation.additive => add(&under, &value),
                _ => value,
            };
            changed.insert((animation.target, name), value);
        }
        let mut out = String::with_capacity(self.source.len());
        let removed: Vec<NodeId> = self.animations.iter().map(|a| a.node).collect();
        write_node(&mut out, doc.root_element(), &changed, &removed, true);
        out
    }

    fn local(&self, at: usize, time: f32) -> f32 {
        match self.period {
            Some((base, period)) if self.cyclic[at] && time > base => {
                base + (time - base).rem_euclid(period)
            }
            _ => time,
        }
    }
}

fn animation(node: Node) -> Option<Animation> {
    let tag = node.tag_name().name();
    if !matches!(tag, "animate" | "animateTransform" | "set") {
        return None;
    }
    let target = node.parent_element()?;
    let attribute = node.attribute("attributeName")?.to_owned();
    let set = tag == "set";
    let split = |v: &str| {
        v.split(';')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let mut to_only = false;
    let values = if set {
        vec![node.attribute("to")?.to_owned()]
    } else if let Some(values) = node.attribute("values") {
        split(values)
    } else {
        let to = node.attribute("to")?.to_owned();
        match node.attribute("from") {
            Some(from) => vec![from.to_owned(), to],
            None => {
                to_only = true;
                vec![to]
            }
        }
    };
    if values.is_empty() {
        return None;
    }
    let begins = node.attribute("begin").map_or_else(
        || vec![Begin::At(0.0)],
        |v| split(v).iter().filter_map(|v| begin(v)).collect(),
    );
    let repeat = match node.attribute("repeatCount") {
        Some("indefinite") => f32::INFINITY,
        Some(count) => count.parse().unwrap_or(1.0),
        None => 1.0,
    };
    let mode = match node.attribute("calcMode") {
        Some("discrete") => Mode::Discrete,
        Some("spline") => Mode::Spline,
        _ => Mode::Linear,
    };
    let numbers = |v: &str| {
        v.split(|c: char| c == ',' || c.is_ascii_whitespace())
            .filter(|v| !v.is_empty())
            .filter_map(|v| v.parse::<f32>().ok())
            .collect::<Vec<_>>()
    };
    let splines = node
        .attribute("keySplines")
        .map(|v| {
            split(v)
                .iter()
                .filter_map(|v| numbers(v).try_into().ok())
                .collect()
        })
        .unwrap_or_default();
    Some(Animation {
        node: node.id(),
        target: target.id(),
        id: node.attribute("id").map(str::to_owned),
        attribute,
        transform: (tag == "animateTransform")
            .then(|| node.attribute("type").unwrap_or("translate").to_owned()),
        set,
        begins,
        dur: node.attribute("dur").and_then(clock),
        repeat,
        freeze: node.attribute("fill") == Some("freeze"),
        values,
        to_only,
        key_times: node
            .attribute("keyTimes")
            .map(|v| split(v).iter().filter_map(|v| v.parse().ok()).collect())
            .unwrap_or_default(),
        splines,
        mode,
        additive: node.attribute("additive") == Some("sum"),
    })
}

fn clock(value: &str) -> Option<f32> {
    let value = value.trim();
    let (number, scale) = if let Some(v) = value.strip_suffix("ms") {
        (v, 0.001)
    } else if let Some(v) = value.strip_suffix("min") {
        (v, 60.0)
    } else {
        (value.strip_suffix('s').unwrap_or(value), 1.0)
    };
    let seconds = number.trim().parse::<f32>().ok()? * scale;
    seconds.is_finite().then_some(seconds)
}

fn begin(value: &str) -> Option<Begin> {
    if let Some(at) = clock(value) {
        return Some(Begin::At(at));
    }
    for (word, at_end) in [(".begin", false), (".end", true)] {
        let Some(found) = value.rfind(word) else {
            continue;
        };
        let rest = value[found + word.len()..].trim();
        let offset = if rest.is_empty() {
            0.0
        } else {
            clock(&rest.replace([' ', '+'], ""))?
        };
        return Some(Begin::Sync {
            id: value[..found].to_owned(),
            at_end,
            offset,
        });
    }
    None
}

fn schedule(animations: &[Animation]) -> Vec<Vec<f32>> {
    let ids: HashMap<&str, usize> = animations
        .iter()
        .enumerate()
        .filter_map(|(at, a)| Some((a.id.as_deref()?, at)))
        .collect();
    let mut instances: Vec<Vec<f32>> = vec![Vec::new(); animations.len()];
    let mut queue: Vec<(usize, f32)> = Vec::new();
    for (at, animation) in animations.iter().enumerate() {
        for begin in &animation.begins {
            if let Begin::At(time) = begin {
                queue.push((at, *time));
            }
        }
    }
    let mut total = 0;
    while let Some((at, time)) = queue.pop() {
        if !(0.0..=HORIZON).contains(&time)
            || total >= MAX_INSTANCES
            || instances[at].iter().any(|t| (t - time).abs() < 1e-4)
        {
            continue;
        }
        instances[at].push(time);
        total += 1;
        for (next, animation) in animations.iter().enumerate() {
            for begin in &animation.begins {
                let Begin::Sync { id, at_end, offset } = begin else {
                    continue;
                };
                if ids.get(id.as_str()) != Some(&at) {
                    continue;
                }
                let after = if *at_end {
                    match animations[at].active() {
                        Some(active) => active,
                        None => continue,
                    }
                } else {
                    0.0
                };
                queue.push((next, time + after + offset));
            }
        }
    }
    for list in &mut instances {
        list.sort_by(f32::total_cmp);
    }
    instances
}

fn cycles(animations: &[Animation]) -> Vec<bool> {
    let ids: HashMap<&str, usize> = animations
        .iter()
        .enumerate()
        .filter_map(|(at, a)| Some((a.id.as_deref()?, at)))
        .collect();
    let parents: Vec<Vec<usize>> = animations
        .iter()
        .map(|a| {
            a.begins
                .iter()
                .filter_map(|b| match b {
                    Begin::Sync { id, .. } => ids.get(id.as_str()).copied(),
                    Begin::At(_) => None,
                })
                .collect()
        })
        .collect();
    let ancestors = |from: usize| {
        let mut seen = vec![false; animations.len()];
        let mut stack = parents[from].clone();
        while let Some(at) = stack.pop() {
            if !std::mem::replace(&mut seen[at], true) {
                stack.extend(&parents[at]);
            }
        }
        seen
    };
    let on_loop: Vec<bool> = (0..animations.len()).map(|at| ancestors(at)[at]).collect();
    (0..animations.len())
        .map(|at| on_loop[at] || ancestors(at).iter().zip(&on_loop).any(|(a, l)| *a && *l))
        .collect()
}

fn period(instances: &[Vec<f32>], cyclic: &[bool]) -> Option<(f32, f32)> {
    let list = instances
        .iter()
        .zip(cyclic)
        .find(|(list, cyclic)| **cyclic && list.len() >= 4)?
        .0;
    let at = list.len() / 2;
    let period = list[at] - list[at - 1];
    let base = instances
        .iter()
        .zip(cyclic)
        .filter(|(_, cyclic)| **cyclic)
        .filter_map(|(list, _)| list.get(2))
        .fold(list[at - 1], |base, t| base.max(*t));
    (period > 1e-3).then_some((base, period))
}

fn progress(animation: &Animation, elapsed: f32) -> Option<f32> {
    let elapsed = elapsed.max(0.0);
    let Some(dur) = animation.dur.filter(|d| *d > 0.0) else {
        return Some(0.0);
    };
    let active = dur * animation.repeat;
    if elapsed >= active - 1e-4 {
        let last = animation.repeat.fract();
        return animation
            .freeze
            .then_some(if last > 0.0 { last } else { 1.0 });
    }
    Some((elapsed % dur) / dur)
}

fn value(animation: &Animation, progress: f32, under: Option<&str>) -> String {
    if animation.set {
        return animation.values[0].clone();
    }
    let mut values: Vec<&str> = animation.values.iter().map(String::as_str).collect();
    if animation.to_only {
        values.insert(0, under.unwrap_or(values[0]));
    }
    let count = values.len();
    if count == 1 {
        return values[0].to_owned();
    }
    let times = &animation.key_times;
    let timed = times.len() == count;
    if animation.mode == Mode::Discrete {
        let at = if timed {
            times.iter().rposition(|t| *t <= progress).unwrap_or(0)
        } else {
            ((progress * count as f32) as usize).min(count - 1)
        };
        return values[at].to_owned();
    }
    let at = if timed {
        times
            .iter()
            .rposition(|t| *t <= progress)
            .unwrap_or(0)
            .min(count - 2)
    } else {
        ((progress * (count - 1) as f32) as usize).min(count - 2)
    };
    let (from, to) = if timed {
        (times[at], times[at + 1])
    } else {
        (
            at as f32 / (count - 1) as f32,
            (at + 1) as f32 / (count - 1) as f32,
        )
    };
    let mut local = if to > from {
        ((progress - from) / (to - from)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    if animation.mode == Mode::Spline
        && let Some(spline) = animation.splines.get(at)
    {
        local = ease(*spline, local);
    }
    mix(values[at], values[at + 1], local)
}

fn ease([x1, y1, x2, y2]: [f32; 4], x: f32) -> f32 {
    let bezier = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if bezier(x1, x2, middle) < x {
            low = middle;
        } else {
            high = middle;
        }
    }
    bezier(y1, y2, (low + high) / 2.0)
}

enum Part<'a> {
    Number(f32, &'a str),
    Other(char),
}

fn parts(value: &str) -> Vec<Part<'_>> {
    let bytes = value.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let start = at;
        let mut end = at;
        if matches!(bytes[end], b'+' | b'-') {
            end += 1;
        }
        let mut digits = 0;
        let mut dot = false;
        while end < bytes.len() && (bytes[end].is_ascii_digit() || (bytes[end] == b'.' && !dot)) {
            dot |= bytes[end] == b'.';
            digits += usize::from(bytes[end].is_ascii_digit());
            end += 1;
        }
        if digits > 0 && end < bytes.len() && matches!(bytes[end], b'e' | b'E') {
            let mut exponent = end + 1;
            if exponent < bytes.len() && matches!(bytes[exponent], b'+' | b'-') {
                exponent += 1;
            }
            if exponent < bytes.len() && bytes[exponent].is_ascii_digit() {
                while exponent < bytes.len() && bytes[exponent].is_ascii_digit() {
                    exponent += 1;
                }
                end = exponent;
            }
        }
        if digits > 0
            && let Ok(number) = value[start..end].parse()
        {
            out.push(Part::Number(number, &value[start..end]));
            at = end;
            continue;
        }
        let Some(ch) = value[at..].chars().next() else {
            break;
        };
        if !ch.is_ascii_whitespace() && ch != ',' {
            out.push(Part::Other(ch));
        }
        at += ch.len_utf8();
    }
    out
}

fn combine(a: &str, b: &str, f: impl Fn(f32, f32) -> f32) -> Option<String> {
    let (a, b) = (parts(a), parts(b));
    if a.len() != b.len() {
        return None;
    }
    let mut out = String::new();
    for pair in a.iter().zip(&b) {
        match pair {
            (Part::Number(x, text), Part::Number(y, _)) => {
                if !out.is_empty() {
                    out.push(' ');
                }
                let value = f(*x, *y);
                if value == *x {
                    out.push_str(text);
                } else {
                    number(&mut out, value);
                }
            }
            (Part::Other(x), Part::Other(y)) if x == y => {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push(*x);
            }
            _ => return None,
        }
    }
    Some(out)
}

fn mix(from: &str, to: &str, t: f32) -> String {
    combine(from, to, |a, b| {
        if t <= 0.0 {
            a
        } else if t >= 1.0 {
            b
        } else {
            a + (b - a) * t
        }
    })
    .unwrap_or_else(|| if t < 0.5 { from } else { to }.to_owned())
}

fn add(under: &str, value: &str) -> String {
    combine(under, value, |a, b| a + b).unwrap_or_else(|| value.to_owned())
}

pub(crate) fn number(out: &mut String, value: f32) {
    let rounded = (f64::from(value) * 10_000.0).round() / 10_000.0;
    let _ = write!(out, "{}", if rounded == 0.0 { 0.0 } else { rounded });
}

fn base(target: Node, name: &str) -> Option<String> {
    const INHERITED: [&str; 5] = [
        "fill-opacity",
        "stroke-opacity",
        "stroke-width",
        "stroke-dasharray",
        "stroke-dashoffset",
    ];
    let own = if INHERITED.contains(&name) {
        target.ancestors().find_map(|n| n.attribute(name))
    } else {
        target.attribute(name)
    };
    let fallback = match name {
        "opacity" | "fill-opacity" | "stroke-opacity" | "stroke-width" => "1",
        "stroke-dashoffset" | "x" | "y" | "cx" | "cy" | "r" | "rx" | "ry" | "width" | "height" => {
            "0"
        }
        _ => return own.map(str::to_owned),
    };
    Some(own.unwrap_or(fallback).to_owned())
}

fn escape(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
}

fn write_node(
    out: &mut String,
    node: Node,
    changed: &HashMap<(NodeId, &str), String>,
    removed: &[NodeId],
    root: bool,
) {
    if node.is_text() {
        escape(out, node.text().unwrap_or_default());
        return;
    }
    if !node.is_element() || removed.contains(&node.id()) {
        return;
    }
    let name = node.tag_name().name();
    out.push('<');
    out.push_str(name);
    if root {
        out.push_str(r#" xmlns="http://www.w3.org/2000/svg""#);
    }
    let mut written = Vec::new();
    for attribute in node.attributes() {
        let key = attribute.name();
        written.push(key);
        let value = changed
            .get(&(node.id(), key))
            .map_or(attribute.value(), String::as_str);
        let _ = write!(out, " {key}=\"");
        escape(out, value);
        out.push('"');
    }
    let mut extra: Vec<_> = changed
        .iter()
        .filter(|((id, key), _)| *id == node.id() && !written.contains(key))
        .collect();
    extra.sort_by(|a, b| a.0.1.cmp(b.0.1));
    for ((_, key), value) in extra {
        let _ = write!(out, " {key}=\"");
        escape(out, value);
        out.push('"');
    }
    out.push('>');
    for child in node.children() {
        write_node(out, child, changed, removed, false);
    }
    let _ = write!(out, "</{name}>");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svg(body: &str) -> String {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">{body}</svg>"#)
    }

    fn motion(body: &str) -> Motion {
        Motion::parse(&svg(body)).expect("an animation")
    }

    #[test]
    fn a_still_document_has_no_motion() {
        assert!(Motion::parse(&svg(r#"<path d="M0 0"/>"#)).is_none());
    }

    #[test]
    fn a_frozen_stroke_draws_in_and_stays() {
        let m = motion(
            r#"<path stroke-dasharray="10" stroke-dashoffset="10"><animate fill="freeze" attributeName="stroke-dashoffset" begin="0.3s" dur="0.2s" to="0"/></path>"#,
        );
        assert!(m.frame(0.0).contains(r#"stroke-dashoffset="10""#));
        assert!(m.frame(0.4).contains(r#"stroke-dashoffset="5""#));
        assert!(m.frame(9.0).contains(r#"stroke-dashoffset="0""#));
        assert!(!m.frame(9.0).contains("animate"));
        assert_eq!(m.end(), Some(0.5));
        assert_eq!(m.still_time(), 0.5);
    }

    #[test]
    fn a_loop_never_ends_and_wraps() {
        let m = motion(
            r#"<circle r="0"><animate attributeName="r" dur="1s" repeatCount="indefinite" values="0;10"/></circle>"#,
        );
        assert_eq!(m.end(), None);
        assert!(m.frame(0.5).contains(r#"r="5""#));
        assert!(m.frame(7.25).contains(r#"r="2.5""#));
        assert!(m.frame(m.still_time()).contains(r#"r="5""#));
    }

    #[test]
    fn a_chain_that_restarts_itself_stays_periodic_past_the_horizon() {
        let m = motion(
            r#"<circle r="0"><animate id="a" attributeName="r" begin="0;b.end+0.5s" dur="1s" values="0;10;0"/></circle><circle r="0"><animate id="b" attributeName="r" begin="a.begin+0.5s" dur="1s" values="0;10;0"/></circle>"#,
        );
        assert_eq!(m.end(), None);
        let first = m.frame(2.5);
        assert!(first.contains(r#"r="10""#));
        assert_eq!(m.frame(2.5 + 2.0 * 400.0), first);
    }

    #[test]
    fn paths_and_transforms_interpolate() {
        let m = motion(
            r#"<path d="M0 0h10"><animate attributeName="d" dur="1s" values="M0 0h10;M2 4h20"/></path>"#,
        );
        assert!(
            m.frame(0.5).contains(r#"d="M 1 2 h 15""#),
            "{}",
            m.frame(0.5)
        );
        let m = motion(
            r#"<g><animateTransform attributeName="transform" type="rotate" dur="2s" repeatCount="indefinite" values="0 12 12;360 12 12"/></g>"#,
        );
        assert!(m.frame(0.5).contains(r#"transform="rotate(90 12 12)""#));
    }

    #[test]
    fn set_switches_at_its_time() {
        let m = motion(
            r#"<path opacity="0"><set fill="freeze" attributeName="opacity" begin="1s" to="1"/></path>"#,
        );
        assert!(m.frame(0.9).contains(r#"opacity="0""#));
        assert!(m.frame(1.1).contains(r#"opacity="1""#));
    }

    #[test]
    fn a_spline_bends_the_time() {
        assert!((ease([0.0, 0.0, 1.0, 1.0], 0.3) - 0.3).abs() < 1e-3);
        assert!(ease([0.0, 1.0, 0.0, 1.0], 0.2) > 0.7);
    }
}
