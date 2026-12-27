---
title: Icon Fonts
summary: Build a font from the icons you list and draw them as glyphs.
---

## Build the font

Install the CLI's libraries once, in the checkout's `cli` folder, then build from your app.

```bash
cd supernsh-icons/cli
bun install
cd ../../my-app
node ../supernsh-icons/cli/nsh-icons.ts font ph:house-fill ph:heart-fill --out assets/icons.ttf --map src/icon-font.ts
```

This assumes the checkout sits beside your app. `--family` sets the font family, `NshIcons` by default.

## Draw a glyph

Importing the map registers the font.

```tsx
import { Glyph } from "supernsh-icons";
import { phHeartFill } from "./icon-font";

export function Liked() {
  return <Glyph glyph={phHeartFill} size={24} color="#4f46e5" label="Liked" />;
}
```

For Rust, `--lang rust` writes `FONT`, the font bytes, and one `supernsh_icons::Glyph` per icon. Register the bytes with NSH's `Root::font`, then draw with `supernsh_icons::glyph` or `ui::glyph()`.

## What a font cannot hold

The CLI refuses icons drawn with strokes, which covers Lucide, Tabler and most outline sets, and multicolor icons. Use the SVG form for those. Filled sets such as Phosphor's `-fill` icons work.
