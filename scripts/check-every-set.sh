#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

root=$PWD
app=$(mktemp -d)
trap 'rm -rf "$app"' EXIT

imports=""
icons=""
sets=""
dependencies="\"supernsh-icons\": { \"path\": \"$root\" }"
n=0
for dir in "$root"/sets/*/; do
  dir=${dir%/}
  prefix=${dir##*/}
  first=$(grep -m1 -o '^export const [A-Za-z0-9_]*: IconData' "$dir/tsx/index.ts" | awk '{ sub(":", "", $3); print $3 }')
  [ -n "$first" ] || { echo "$prefix exports no icon" >&2; exit 1; }
  imports+="import { $first, set as set$n } from \"supernsh-icons-$prefix\";"$'\n'
  icons+="$first, "
  sets+="set$n, "
  dependencies+=", \"supernsh-icons-$prefix\": { \"path\": \"$dir\" }"
  n=$((n + 1))
done

cd "$app"
cat > nsh.json <<JSON
{ "name": "every set", "id": "dev.supernsh.everyset", "entry": "App.tsx", "dependencies": { $dependencies } }
JSON
cat > App.tsx <<TSX
import { mount, View } from "nsh";
import { Icon } from "supernsh-icons";
import { find } from "supernsh-icons/set";
$imports
const first = [$icons];
const found = [$sets].flatMap((set) => {
  const icon = find(set.ALL, set.ALL[set.ALL.length - 1].name);
  return icon && set.ALL.length === set.INFO.total ? [icon] : [];
});

mount(() => (
  <View>
    {[...first, ...found].map((icon) => (
      <Icon icon={icon} label={\`\${icon.set}:\${icon.name}\`} />
    ))}
  </View>
));
TSX
nsh init .
nsh check
nsh build
echo "$n sets checked and bundled"
