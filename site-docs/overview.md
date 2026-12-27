---
title: Overview & Installation
summary: Iconify icons for Native Shell apps in Rust and TSX, with a crate per popular set.
---

## What it is

`supernsh-icons` draws SVG icons and icon font glyphs, and holds no icons itself. Each of 35 popular [Iconify](https://iconify.design) sets is its own crate, `supernsh-icons-<set>`. A command line tool writes icons from any other set into your app.

## Installation

For a TSX app, add the base package and each set you use:

```bash
nsh add supernsh-icons
nsh add supernsh-icons-lucide
nsh add supernsh-icons-logos
```

For a Rust app:

```bash
cargo add supernsh-icons supernsh-icons-lucide supernsh-icons-logos
```

The packages contain Rust, so a TSX app that adds them needs a Rust toolchain. A web build also needs LLVM's `clang` and `llvm-ar`.

## Quick start

```tsx
import { View } from "nsh";
import { Icon } from "supernsh-icons";
import { logosRust } from "supernsh-icons-logos";
import { lucideHeart } from "supernsh-icons-lucide";

export function Badges() {
  return (
    <View class="flex-row gap-3 text-foreground">
      <Icon icon={lucideHeart} size={24} color="#4f46e5" label="Like" />
      <Icon icon={logosRust} size={24} label="Rust" />
    </View>
  );
}
```
```rust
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
```

The Rust sample also needs `nsh-core`, which a Rust app already depends on.

## Color and labels

A one color icon takes the text color around it, or `color`. An icon that uses an SVG mask, filter or pattern, as many in `line-md` do, takes the theme's `foreground` color instead, unless you set `color`. Logos and flags keep their own colors. Give an icon a `label` when it stands alone. Without one, screen readers skip it.

## Platform support

The icons are drawn by NSH itself, with no platform code. They target macOS, iOS, Android, Windows, Linux and web. CI draws the TSX example with AppKit on macOS and runs the tests headless; it does not compare rendered pixels on other platforms.

## Limits

- Rust's `icon()` helper leaves out SVG masks, filters and patterns. Use `ui::icon()` for icons that need them, such as circle flags.
- The command line tool is not published. Run it from a checkout of the repository.
- Icon fonts hold only filled, one color icons.
- Each set keeps its own license. See [Choosing icons](/icons/latest/docs/guides/choosing-icons/).
