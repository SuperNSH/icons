use nsh_core::prelude::*;

use crate::motion::{Motion, is_animated};

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) enum Plan {
    Vector(String),
    Bitmap(String),
}

impl Plan {
    pub(crate) fn markup(&self) -> &str {
        match self {
            Plan::Vector(markup) | Plan::Bitmap(markup) => markup,
        }
    }

    pub(crate) fn is_bitmap(&self) -> bool {
        matches!(self, Plan::Bitmap(_))
    }
}

pub(crate) fn white_masks(markup: &str) -> String {
    let mut out = String::with_capacity(markup.len());
    let mut rest = markup;
    while let Some(start) = rest.find("<mask") {
        let end = rest[start..]
            .find("</mask>")
            .map_or(rest.len(), |end| start + end);
        out.push_str(&rest[..start]);
        out.push_str(&rest[start..end].replace("currentColor", "#fff"));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn still(markup: String) -> Plan {
    Plan::Vector(markup)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn still(markup: String) -> Plan {
    if crate::bake::needs_bake(&markup)
        && let Some(baked) = crate::bake::bake(&markup, false)
    {
        return Plan::Vector(baked);
    }
    if ["<mask", "<filter", "<pattern"]
        .iter()
        .any(|tag| markup.contains(tag))
    {
        Plan::Bitmap(markup)
    } else {
        Plan::Vector(markup)
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn moving(frame: String) -> Plan {
    Plan::Vector(frame)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn moving(frame: String) -> Plan {
    if crate::bake::needs_bake(&frame)
        && let Some(baked) = crate::bake::bake(&frame, true)
    {
        return Plan::Vector(baked);
    }
    Plan::Vector(frame)
}

pub(crate) fn frozen(markup: &str) -> Plan {
    let markup = white_masks(markup);
    match Motion::parse(&markup) {
        Some(motion) => moving(motion.frame(motion.still_time())),
        None => still(markup),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn first(markup: &str, play: bool) -> Plan {
    let white = white_masks(markup);
    match Motion::parse(&white) {
        Some(motion) if play => moving(motion.frame(0.0)),
        _ => frozen(markup),
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn element(markup: &str) -> Plan {
    frozen(markup)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn element(markup: &str) -> Plan {
    let plan = frozen(markup);
    if plan.is_bitmap()
        && let Some(baked) = crate::bake::bake(&white_masks(markup), true)
    {
        return Plan::Vector(baked);
    }
    plan
}

pub(crate) fn moves(markup: &str) -> bool {
    is_animated(markup)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn frames(
    source: impl Fn() -> String + 'static,
    animate: impl Fn() -> bool + 'static,
) -> Signal<Plan> {
    use std::time::Duration;

    const FRAME: Duration = Duration::from_millis(33);

    let shown = signal(untracked(|| {
        first(&source(), animate() && !reduce_motion())
    }));
    let task = stored(None::<Spawned<()>>);
    effect(move || {
        let markup = source();
        let play = animate() && !reduce_motion();
        task.replace(None);
        let Some(motion) = Motion::parse(&white_masks(&markup)).filter(|_| play) else {
            shown.set(frozen(&markup));
            return;
        };
        shown.set(moving(motion.frame(0.0)));
        task.replace(Some(spawn(async move {
            let started = nsh_core::time::now();
            loop {
                timer(FRAME).await;
                let mut time = nsh_core::time::now().duration_since(started).as_secs_f32();
                let end = motion.end();
                if let Some(end) = end {
                    time = time.min(end);
                }
                shown.set(moving(motion.frame(time)));
                if end.is_some_and(|end| time >= end) {
                    break;
                }
            }
        })));
    });
    shown
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn frames(
    source: impl Fn() -> String + 'static,
    animate: impl Fn() -> bool + 'static,
) -> Signal<Plan> {
    let pick = move || {
        let markup = source();
        if animate() && !reduce_motion() {
            Plan::Vector(white_masks(&markup))
        } else {
            frozen(&markup)
        }
    };
    let shown = signal(untracked(&pick));
    effect(move || shown.set(pick()));
    shown
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn line_md(body: &str, view_box: [f32; 4]) -> Plan {
        frozen(&crate::markup(body, view_box))
    }

    fn draws_nothing(markup: &str) -> bool {
        ![
            "<path",
            "<circle",
            "<rect",
            "<ellipse",
            "<polygon",
            "<polyline",
            "<line ",
        ]
        .iter()
        .any(|tag| markup.contains(tag))
    }

    #[test]
    fn every_line_md_icon_is_still_vectors_without_masks_or_animation() {
        let mut empty = Vec::new();
        for icon in supernsh_icons_line_md::set::ALL {
            let plan = line_md(icon.body, icon.view_box);
            assert!(!plan.is_bitmap(), "{} is a bitmap", icon.name);
            for tag in ["<mask", "<animate", "<set "] {
                assert!(!plan.markup().contains(tag), "{} keeps {tag}", icon.name);
            }
            if draws_nothing(plan.markup()) {
                empty.push(icon.name);
            }
        }
        assert!(empty.len() < 10, "these draw nothing: {empty:?}");
    }

    #[test]
    fn every_spinner_is_still_without_animation() {
        for icon in supernsh_icons_svg_spinners::set::ALL {
            let plan = line_md(icon.body, icon.view_box);
            assert!(!plan.markup().contains("<animate"), "{}", icon.name);
            assert!(!draws_nothing(plan.markup()), "{}", icon.name);
        }
    }

    #[test]
    fn current_color_in_a_mask_counts_as_white() {
        let markup =
            r#"<mask id="m"><path fill="currentColor"/></mask><path fill="currentColor"/>"#;
        assert_eq!(
            white_masks(markup),
            r##"<mask id="m"><path fill="#fff"/></mask><path fill="currentColor"/>"##
        );
    }

    #[test]
    fn a_line_that_draws_itself_in_is_whole_when_still() {
        let body = r#"<path fill="none" stroke="currentColor" stroke-dasharray="10" stroke-dashoffset="10" d="M1 1h10"><animate fill="freeze" attributeName="stroke-dashoffset" dur="1s" to="0"/></path>"#;
        let plan = line_md(body, [0.0, 0.0, 12.0, 12.0]);
        assert!(plan.markup().contains(r#"stroke-dashoffset="0""#));
    }
}
