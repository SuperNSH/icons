use nsh_core::prelude::*;
use supernsh_icons::{icon, ui};
use supernsh_icons_logos as logos;
use supernsh_icons_lucide as lucide;

pub fn badges() -> impl IntoElement {
    view()
        .flex_row()
        .gap_3()
        .child(
            icon(lucide::HEART)
                .size(px(24.0))
                .accessible(true)
                .label("Like"),
        )
        .child(ui::icon().icon(ui::IconData::from(logos::RUST)).size(24.0))
}
