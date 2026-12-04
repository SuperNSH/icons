use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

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
    fn needs_image(&self) -> bool {
        ["<mask", "<filter", "<pattern"]
            .iter()
            .any(|tag| self.body.contains(tag))
    }

    fn src(&self) -> ImageSrc {
        ImageSrc::svg_markup(&crate::markup(&self.body, self.view_box()))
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
}

/// Renders an SVG icon at the given size and optional tint color.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let IconProps {
        icon,
        size,
        color,
        label,
    } = props;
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
                move || icon.with(|icon| icon.needs_image()),
                move || {
                    image(move || icon.with(|icon| icon.src()))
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
                svg(move || icon.with(|icon| icon.src()))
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

    fn with_body(body: &'static str) -> IconData {
        IconData {
            body: body.into(),
            ..IconData::default()
        }
    }

    #[test]
    fn only_what_the_svg_element_leaves_out_is_an_image() {
        assert!(with_body(r#"<mask id="m"/><g mask="url(#m)"/>"#).needs_image());
        assert!(with_body(r#"<filter id="f"/>"#).needs_image());
        assert!(with_body(r#"<pattern id="p"/>"#).needs_image());
        assert!(!with_body(r#"<path fill="currentColor"/>"#).needs_image());
        assert!(!with_body(r#"<linearGradient id="g"/>"#).needs_image());
    }

    #[test]
    fn a_box_of_another_length_is_sixteen_by_sixteen() {
        assert_eq!(IconData::default().view_box(), [0.0, 0.0, 16.0, 16.0]);
    }
}
