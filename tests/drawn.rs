#![cfg(not(target_arch = "wasm32"))]

use supernsh_icons::still_picture;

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
        let (markup, bitmap) = still_picture(icon);
        assert!(!bitmap, "{} is a bitmap", icon.name);
        for tag in ["<mask", "<animate", "<set "] {
            assert!(!markup.contains(tag), "{} keeps {tag}", icon.name);
        }
        if draws_nothing(&markup) {
            empty.push(icon.name);
        }
    }
    assert!(empty.len() < 10, "these draw nothing: {empty:?}");
}

#[test]
fn every_spinner_is_still_without_animation() {
    for icon in supernsh_icons_svg_spinners::set::ALL {
        let (markup, _) = still_picture(icon);
        assert!(!markup.contains("<animate"), "{}", icon.name);
        assert!(!draws_nothing(&markup), "{}", icon.name);
    }
}
