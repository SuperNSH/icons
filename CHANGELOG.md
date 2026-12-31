# Changelog

## [0.7.2] - 2026-12-31

- Require NSH 0.12.0.
- The gallery shares with `nsh-share` 0.6.1.

## [0.7.1] - 2026-12-30

- Require NSH 0.12.0.

## [0.7.0] - 2026-12-28

- Animated icons play on every native platform. `Icon` has a new `animate` prop, and reduced motion shows one still frame.
- Rust `icon()` draws masked icons and animates. Masked icons and `currentColor` gradients take the text color on native platforms.
- New in TSX: `supernsh-icons/set` (`IconSet`, `find`), and `set.INFO` and `set.ALL` in every set.
- New in Rust: `svg_markup`, `svg_data_uri` and the `iconify` feature.
- CLI: `add` and `font` read set info, so multicolor and license are right for sets fetched from npm. They check an npm download against the registry's sha512 and no longer replace files they did not write.
- CLI: `font` refuses icons with masks, opacity, gradients, filters, animation or clipping, and winds holes correctly. Export names match the names in the set crates.
- The gallery's Download button works on desktop and mobile. The save dialog was tested without a window only, and the phone share sheet was not tested.
- The two `svg-spinners:gooey-balls` icons are drawn without their goo filter.
- The macOS and iOS simulator drawing checks passed locally on 2026-12-28 while GitHub's macOS runners were busy.

## [0.6.0] - 2026-12-27

- Require NSH 0.11.1.

## [0.5.0] - 2026-12-24

- Require NSH 0.11.0.

## [0.4.0] - 2026-12-19

- Require NSH 0.10.1.

## [0.3.0] - 2026-12-09

- Require NSH 0.9.
- CI run [48341531705](https://github.com/SuperNSH/icons/actions/runs/48341531705) passed every Linux, Windows, Android and web job; with GitHub's macOS runners unavailable, the macOS and iOS jobs' commands passed locally on 2026-12-09.

## [0.2.0] - 2026-11-25

Needs NSH 0.7. The README's "Moving from 0.1" lists what to change.

### Changed

- Each of the 35 sets is a crate of its own, `supernsh-icons-<set>`, for Rust and TSX. `supernsh-icons` draws icons and holds none, and its Cargo features per set are gone. An app downloads only the sets it adds.
- `Icon` and `Glyph` are written once, in Rust, and TSX imports the same components. An icon without a `color` takes the text color around it.
- A set's Rust constants are its crate's: `supernsh_icons_lucide::HEART`. `lookup` is `find` over one set.
- `svgMarkup` and `svgDataUri` come from `supernsh-icons/markup`.

### Added

- The icons of the 35 sets for TSX, without the CLI: `import { lucideHeart } from "supernsh-icons-lucide"`.
- `supernsh_icons::ui`, the components, which draw the icons with masks, filters and patterns whole.

### Removed

- The `supernsh-icons-data-1`, `-2` and `-3` crates and `nsh-icons-codegen`: 0.1.0 is their last version.

## [0.1.0] - 2026-11-24

- First release on crates.io.
