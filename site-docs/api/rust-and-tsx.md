---
title: Rust, TSX & CLI API
summary: The public exports of supernsh-icons and the CLI commands.
---

## TSX: `supernsh-icons`

`Icon` and `Glyph`, with the types `IconData` and `GlyphData`.

| Prop | `Icon` | `Glyph` |
|---|---|---|
| source | `icon` | `glyph` |
| `size` | height, default 24 | font size, default 24 |
| `color` | ignored for multicolor icons | text color |
| `label` | accessibility label | accessibility label |

## TSX: other entry points

- `supernsh-icons/markup`: `svgMarkup`, `svgDataUri`, and the type `SvgParts`.
- `supernsh-icons/iconify`: `resolveAll`, `resolveName`, `fmt`, `tsName`, `rustConst`, `rustName`, and the types `Resolved` and `IconifySet`.
- `supernsh-icons-<set>`: one `IconData` constant per icon.

## Rust: `supernsh_icons`

- **Data**: `Icon` (`set`, `name`, `body`, `view_box`, `multicolor`; methods `width`, `height`, `id`, `markup`), `IconSet`, `Glyph`.
- **Functions**: `icon` (an NSH `Svg` element), `glyph` (an NSH `Text` element), `find`.
- **`ui` module**: the `Icon` and `Glyph` components with `icon()`, `glyph()`, `IconData`, `GlyphData`, `IconProps`, `GlyphProps`.

```rust
pub fn find(icons: &[Icon], name: &str) -> Option<Icon>
pub fn icon(icon: Icon) -> Svg
pub fn glyph(glyph: Glyph) -> Text
```

## Rust: set crates

Each `supernsh_icons_<set>` has one `Icon` constant per icon, plus `set::INFO` and `set::ALL`.

## CLI

| Command | Does |
|---|---|
| `add <set:name>...` | Writes icons as data. `--out`, `--lang ts` or `rust`. |
| `font <set:name>...` | Builds a font and glyph map. `--out`, `--map`, `--family`, `--lang`. |
| `search <text> --set <prefix>` | Lists matching icon names. |
| `sets` | Lists every set. |
| `gallery` | Writes the data for the gallery example. |

Source: [lib.rs](https://github.com/SuperNSH/icons/blob/master/src/lib.rs), [icon.rs](https://github.com/SuperNSH/icons/blob/master/src/ui/icon.rs), [nsh-icons.ts](https://github.com/SuperNSH/icons/blob/master/cli/nsh-icons.ts).
