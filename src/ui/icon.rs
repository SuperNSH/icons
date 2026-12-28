use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::draw::{Plan, frames};

/// SVG icon payload passed from TSX or Rust to [`Icon`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct IconData {
    /// Iconify set prefix (for example `"lucide"`).
    pub set: SharedString,
    /// Icon name within the set.
    pub name: SharedString,
    /// Inner SVG markup without the outer `<svg>` wrapper.
    pub body: SharedString,
    /// Four-element SVG viewBox `[minX, minY, width, height]`.
    pub view_box: Vec<f32>,
    /// True when the icon uses fixed palette colors instead of `currentColor`.
    pub multicolor: bool,
}

impl IconData {
    fn markup(&self) -> String {
        crate::markup(&self.body, self.view_box())
    }

    fn view_box(&self) -> [f32; 4] {
        self.view_box
            .as_slice()
            .try_into()
            .unwrap_or([0.0, 0.0, 16.0, 16.0])
    }
}

impl From<crate::Icon> for IconData {
    fn from(icon: crate::Icon) -> Self {
        Self {
            set: icon.set.into(),
            name: icon.name.into(),
            body: icon.body.into(),
            view_box: icon.view_box.to_vec(),
            multicolor: icon.multicolor,
        }
    }
}

/// Properties for the [`Icon`] component.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconProps {
    /// Icon data to render.
    pub icon: Prop<IconData>,
    /// Height in logical pixels; width scales with the viewBox aspect ratio.
    #[prop(default = 24.0)]
    pub size: Prop<f32>,
    /// Tint color for monochrome icons; ignored for multicolor icons.
    pub color: Prop<Option<Hsla>>,
    /// Accessibility label; omit for decorative icons.
    pub label: Prop<Option<SharedString>>,
    /// Plays an animated icon; false shows one still frame, as the system's
    /// reduced motion setting does.
    #[prop(default = true)]
    pub animate: Prop<bool>,
}

/// Renders an SVG icon at the given size and optional tint color.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let IconProps {
        icon,
        size,
        color,
        label,
        animate,
    } = props;
    let shown = frames(
        move || icon.with(|icon| icon.markup()),
        move || animate.get(),
    );
    view()
        .w(move || {
            let [_, _, width, height] = icon.with(|icon| icon.view_box());
            px(if height > 0.0 {
                size.get() * width / height
            } else {
                size.get()
            })
        })
        .h(move || px(size.get()))
        .flex_shrink_0()
        .accessible(move || label.get().is_some())
        .accessibility_elements_hidden(move || label.get().is_none())
        .role(AccessibilityRole::Image)
        .label(move || label.get().unwrap_or_default())
        .child(
            when(
                move || shown.with(Plan::is_bitmap),
                move || {
                    image(move || shown.with(|plan| ImageSrc::svg_markup(plan.markup())))
                        .size_full()
                        .style_with(move |style| {
                            let tint = match color.get() {
                                _ if icon.with(|icon| icon.multicolor) => None,
                                Some(color) => Some(color.into()),
                                None => tokens().color("foreground"),
                            };
                            match tint {
                                Some(tint) => style.tint_color(tint),
                                None => style,
                            }
                        })
                },
            )
            .otherwise(move || {
                svg(move || shown.with(|plan| ImageSrc::svg_markup(plan.markup())))
                    .size_full()
                    .style_with(move |style| match color.get() {
                        Some(color) => style.text_color(color),
                        None => style,
                    })
            }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::still;

    fn with_body(body: &'static str) -> IconData {
        IconData {
            body: body.into(),
            view_box: vec![0.0, 0.0, 16.0, 16.0],
            ..IconData::default()
        }
    }

    fn is_bitmap(body: &'static str) -> bool {
        still(with_body(body).markup()).is_bitmap()
    }

    #[test]
    fn only_what_cannot_be_vectors_is_an_image() {
        assert!(is_bitmap(
            r#"<filter id="f"><feGaussianBlur stdDeviation="1"/></filter><path filter="url(#f)" d="M0 0h8v8z"/>"#
        ));
        assert!(is_bitmap(r#"<pattern id="p"/>"#));
        assert!(!is_bitmap(
            r##"<mask id="m"><path fill="#fff" d="M0 0h8v8z"/></mask><path mask="url(#m)" d="M0 0h16v16z"/>"##
        ));
        assert!(!is_bitmap(r#"<path fill="currentColor"/>"#));
        assert!(!is_bitmap(r#"<linearGradient id="g"/>"#));
    }

    #[test]
    fn a_box_of_another_length_is_sixteen_by_sixteen() {
        assert_eq!(IconData::default().view_box(), [0.0, 0.0, 16.0, 16.0]);
    }
}
