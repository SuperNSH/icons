#[cfg(not(target_arch = "wasm32"))]
mod bake;
mod draw;
#[cfg(feature = "iconify")]
pub mod iconify;
mod motion;
pub mod ui;

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    pub set: &'static str,
    pub name: &'static str,
    pub body: &'static str,
    pub view_box: [f32; 4],
    pub multicolor: bool,
}

impl Icon {
    pub fn width(&self) -> f32 {
        self.view_box[2]
    }

    pub fn height(&self) -> f32 {
        self.view_box[3]
    }

    pub fn id(&self) -> String {
        format!("{}:{}", self.set, self.name)
    }

    pub fn markup(&self) -> String {
        markup(self.body, self.view_box)
    }
}

pub fn svg_markup(icon: &Icon) -> String {
    icon.markup()
}

pub fn svg_data_uri(icon: &Icon) -> String {
    let mut uri = String::from("data:image/svg+xml,");
    for byte in icon.markup().bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSet {
    pub prefix: &'static str,
    pub name: &'static str,
    pub license: &'static str,
    pub author: &'static str,
    pub multicolor: bool,
    pub total: usize,
}

pub fn find(icons: &[Icon], name: &str) -> Option<Icon> {
    icons
        .binary_search_by(|icon| icon.name.cmp(name))
        .ok()
        .map(|at| icons[at])
}

#[doc(hidden)]
pub fn still_picture(icon: &Icon) -> (String, bool) {
    let plan = draw::frozen(&icon.markup());
    (plan.markup().to_owned(), plan.is_bitmap())
}

pub fn icon(icon: Icon) -> Svg {
    let markup = icon.markup();
    if !draw::moves(&markup) {
        return svg(ImageSrc::svg_markup(draw::element(&markup).markup()));
    }
    let shown = draw::frames(move || markup.clone(), || true);
    svg(move || ImageSrc::svg_markup(shown.with(|plan| plan.markup().to_owned()).as_str()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    pub family: &'static str,
    pub codepoint: char,
}

pub fn glyph(glyph: Glyph) -> Text {
    text(glyph.codepoint.to_string()).font_family(glyph.family)
}

fn markup(body: &str, [left, top, width, height]: [f32; 4]) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{left} {top} {width} {height}" width="{width}" height="{height}">{body}</svg>"#
    )
}

#[native_module("supernsh-icons")]
fn native(registry: &mut Registry) {
    registry.register::<ui::Icon>().register::<ui::Glyph>();
}
