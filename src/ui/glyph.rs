use nsh_core::prelude::*;

/// Icon-font glyph payload passed from TSX or Rust to [`Glyph`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct GlyphData {
    /// Registered font family name.
    pub family: SharedString,
    /// Unicode codepoint for the glyph.
    pub codepoint: u32,
}

impl From<crate::Glyph> for GlyphData {
    fn from(glyph: crate::Glyph) -> Self {
        Self {
            family: glyph.family.into(),
            codepoint: glyph.codepoint.into(),
        }
    }
}

/// Properties for the [`Glyph`] component.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GlyphProps {
    /// Glyph font family and codepoint to render.
    pub glyph: Prop<GlyphData>,
    /// Font size in logical pixels.
    #[prop(default = 24.0)]
    pub size: Prop<f32>,
    /// Text color applied to the glyph.
    pub color: Prop<Option<Hsla>>,
    /// Accessibility label; omit for decorative glyphs.
    pub label: Prop<Option<SharedString>>,
}

/// Renders a single icon-font glyph.
#[component]
pub fn Glyph(props: GlyphProps) -> impl IntoElement {
    let GlyphProps {
        glyph,
        size,
        color,
        label,
    } = props;
    text(move || {
        char::from_u32(glyph.get().codepoint)
            .map(String::from)
            .unwrap_or_default()
    })
    .font_family(move || glyph.get().family)
    .text_size(move || px(size.get()))
    .style_with(move |style| match color.get() {
        Some(color) => style.text_color(color),
        None => style,
    })
    .accessible(move || label.get().is_some())
    .accessibility_elements_hidden(move || label.get().is_none())
    .label(move || label.get().unwrap_or_default())
}
