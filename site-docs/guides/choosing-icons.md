---
title: Choosing Icons
summary: Use a set crate, look icons up by name, or write icons from any other set with the CLI.
---

## Sets with a crate

`akar-icons`, `ant-design`, `bi`, `bx`, `carbon`, `circle-flags`, `codicon`, `devicon`, `fa7-brands`, `fa7-regular`, `fa7-solid`, `fe`, `flag`, `fluent`, `heroicons`, `hugeicons`, `iconoir`, `ion`, `line-md`, `logos`, `lucide`, `majesticons`, `material-symbols`, `mdi`, `mingcute`, `mynaui`, `octicon`, `ph`, `radix-icons`, `ri`, `simple-icons`, `solar`, `streamline`, `svg-spinners`, `tabler`.

Names follow Iconify. In TSX `lucide:heart` is `lucideHeart` from `supernsh-icons-lucide`. In Rust it is `HEART` in `supernsh_icons_lucide`. Only the icons you name go into the app. A misspelled TSX import fails `nsh check`.

## Look up by name

Each Rust set crate has `set::INFO` with the name, license and count, and a sorted `set::ALL`.

```rust
use supernsh_icons::{Icon, find};
use supernsh_icons_lucide as lucide;

pub fn by_name(name: &str) -> Option<Icon> {
    find(lucide::set::ALL, name)
}
```

Naming `ALL` puts the whole set in the binary.

## Any other set

The CLI writes the icons you name into a file. It runs on Node 24 or Bun, from a checkout.

```bash
git clone https://github.com/SuperNSH/icons supernsh-icons
node supernsh-icons/cli/nsh-icons.ts search home --set mdi-light
node supernsh-icons/cli/nsh-icons.ts add mdi-light:home --out src/icons.ts
```

`add` keeps the icons the file already lists. `--lang rust` writes `supernsh_icons::Icon` constants. `sets` lists every set with its count and license.

## Licenses

The library code is MIT. Each icon set keeps its own license, listed in [NOTICE.md](https://github.com/SuperNSH/icons/blob/master/NOTICE.md). Font Awesome, Solar, Streamline and Codicons are CC BY 4.0, which asks for attribution in your app. None of the sets with a crate is marked copyleft or non-commercial. Some sets the CLI can fetch are, marked in [sets.md](https://github.com/SuperNSH/icons/blob/master/docs/sets.md).
