use nsh_core::prelude::*;
use supernsh_icons_line_md as line_md;

#[native_module("frames-rust")]
fn native(registry: &mut Registry) {
    registry.register::<RustBeer>();
}

/// The Rust `icon()` element drawing a masked icon.
#[component]
pub fn RustBeer() -> impl IntoElement {
    supernsh_icons::icon(line_md::BEER).size(px(64.0))
}
