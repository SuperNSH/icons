#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

root=$PWD
version=$(cargo metadata --no-deps --format-version 1 | jq -er '.packages[] | select(.name == "supernsh-icons") | .version')
for crate in supernsh-icons supernsh-icons-logos supernsh-icons-lucide; do
  tarball=$root/target/package/$crate-$version.crate
  [ -f "$tarball" ] || { echo "missing $tarball; run scripts/publish-crates.sh verify first" >&2; exit 1; }
  entries=$(tar -tzf "$tarball")
  grep -q "/nsh\.json$" <<< "$entries" || { echo "$tarball is missing nsh.json" >&2; exit 1; }
  grep -q "/tsx/" <<< "$entries" || { echo "$tarball is missing tsx/" >&2; exit 1; }
done

base_pkg=$root/target/package/supernsh-icons-$version
[ -d "$base_pkg" ] || tar -xzf "$base_pkg.crate" -C "$root/target/package"

# Verify the unpacked base .crate tarball directly (catches missing Cargo.toml include entries).
app=$(mktemp -d)
trap 'rm -rf "$app"' EXIT
cd "$app"
echo '{ "name": "consumer", "id": "dev.supernsh.consumer", "entry": "App.tsx" }' > nsh.json
cat > App.tsx <<'TSX'
import { mount, View } from "nsh";
import { Glyph, Icon } from "supernsh-icons";
import { tsName } from "supernsh-icons/iconify";
import { svgMarkup } from "supernsh-icons/markup";

const sample = { set: "lucide", name: "heart", body: "<path d=\"M0 0\"/>", viewBox: [0, 0, 24, 24], multicolor: false };

mount(() => (
  <View accessibilityLabel={`${tsName(sample.set, sample.name)}:${svgMarkup(sample)}`}>
    <Icon icon={sample} color="#e11d48" label="Like" />
    <Glyph glyph={{ family: "NshIcons", codepoint: 0xe000 }} label="Glyph" />
  </View>
));
TSX
nsh init .
nsh add --path "$base_pkg"
nsh check
nsh build

# Verify base + set crates together from the workspace (avoids crates.io checksum conflicts before release).
rm -rf "$app"/* "$app"/.[!.]*
echo '{ "name": "consumer", "id": "dev.supernsh.consumer", "entry": "App.tsx" }' > nsh.json
cat > App.tsx <<'TSX'
import { mount, View } from "nsh";
import { Glyph, Icon } from "supernsh-icons";
import { tsName } from "supernsh-icons/iconify";
import { svgMarkup } from "supernsh-icons/markup";
import { logosRust } from "supernsh-icons-logos";
import { lucideHeart } from "supernsh-icons-lucide";

mount(() => (
  <View accessibilityLabel={`${tsName(lucideHeart.set, lucideHeart.name)}:${svgMarkup(lucideHeart)}`}>
    <Icon icon={lucideHeart} color="#e11d48" label="Like" />
    <Icon icon={logosRust} />
    <Glyph glyph={{ family: "NshIcons", codepoint: 0xe000 }} label="Glyph" />
  </View>
));
TSX
nsh init .
nsh add --path "$root"
nsh add --path "$root/sets/logos"
nsh add --path "$root/sets/lucide"
nsh check
nsh build
sed -i.bak 's/lucideHeart/lucideHeartt/g' App.tsx
if nsh check > check.log 2>&1; then echo "nsh check accepted a misspelled icon" >&2; exit 1; fi
grep -q "lucideHeartt" check.log
