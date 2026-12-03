use nsh_core::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct GlyphData {
    pub family: SharedString,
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

#[derive(Debug, Clone, PartialEq, Props)]
pub struct GlyphProps {
    pub glyph: Prop<GlyphData>,
    #[prop(default = 24.0)]
    pub size: Prop<f32>,
    pub color: Prop<Option<Hsla>>,
    pub label: Prop<Option<SharedString>>,
}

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
