#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(cargo metadata --no-deps --format-version 1 | jq -er '.packages[] | select(.name == "supernsh-icons") | .version')
packages=()
for crate in supernsh-icons supernsh-icons-logos supernsh-icons-lucide; do
  dir=$PWD/target/package/$crate-$version
  tarball=$dir.crate
  [ -f "$tarball" ] || { echo "missing $tarball; run scripts/publish-crates.sh verify first" >&2; exit 1; }
  [ -d "$dir" ] || tar -xzf "$tarball" -C target/package
  packages+=("$dir")
done

app=$(mktemp -d)
trap 'rm -rf "$app"' EXIT
cd "$app"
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
for pkg in "${packages[@]}"; do
  nsh add --path "$pkg"
done
nsh check
nsh build
sed -i.bak 's/lucideHeart/lucideHeartt/g' App.tsx
if nsh check > check.log 2>&1; then echo "nsh check accepted a misspelled icon" >&2; exit 1; fi
grep -q "lucideHeartt" check.log
