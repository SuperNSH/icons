import { type IconifySet, resolveName } from "../tsx/iconify.ts";
import type { ManifestEntry } from "./sources.ts";

interface IconData {
  set: string;
  name: string;
  body: string;
  viewBox: readonly number[];
  multicolor: boolean;
}

export const DEMO_FONT_IDS = ["ph:gear-fill", "ph:heart-fill", "ph:house-fill", "ph:star-fill"];

export interface DemoSet {
  entry: ManifestEntry;
  names: string[];
  sampleIcons: IconData[];
  renamed: Record<string, string>;
}

export function demoSet(entry: ManifestEntry, set: IconifySet, names: string[], renamed: Record<string, string> = {}): DemoSet {
  const listed = set.info?.samples?.filter((name) => resolveName(set, name)) ?? [];
  const picked = (listed.length ? listed : names).slice(0, 6);
  return {
    entry,
    names,
    renamed,
    sampleIcons: picked.map((name) => {
      const icon = resolveName(set, name)!;
      return { set: set.prefix, name, body: icon.body, viewBox: icon.viewBox, multicolor: entry.multicolor };
    }),
  };
}

export function demoIndex(sets: DemoSet[], version: string): string {
  const entries = sets.map((set) => `  {
    prefix: ${JSON.stringify(set.entry.prefix)},
    name: ${JSON.stringify(set.entry.name)},
    license: ${JSON.stringify(set.entry.license)},
    licenseUrl: ${JSON.stringify(set.entry.licenseUrl)},
    restrictive: ${set.entry.restrictive},
    multicolor: ${set.entry.multicolor},
    names: ${jsonLiteral(set.names)},
    renamed: ${JSON.stringify(set.renamed)},
    samples: [
      ${set.sampleIcons.map((icon) => JSON.stringify(icon)).join(",\n      ")}
    ],
  }`);
  return `import type { IconData } from "supernsh-icons";

export interface DemoSet {
  prefix: string;
  name: string;
  license: string;
  licenseUrl: string;
  restrictive: boolean;
  multicolor: boolean;
  names: string[];
  renamed: Record<string, string>;
  samples: IconData[];
}

export const VERSION = ${JSON.stringify(version)};

export const SETS: DemoSet[] = [
${entries.join(",\n")}
];
`;
}

function jsonLiteral(value: unknown): string {
  return `JSON.parse(${JSON.stringify(JSON.stringify(value))})`;
}

export function dataModule(prefix: string, setName: string, license: string, version: string, bodies: Array<[string, [number, number, number, number]]>): string {
  return `export const BODIES: Array<[body: string, viewBox: [number, number, number, number]]> = ${jsonLiteral(bodies)};
`;
}

export function dataIndex(prefixes: string[]): string {
  const entries = prefixes.map((prefix) => `  ${JSON.stringify(prefix)}: () => import(${JSON.stringify(`./${prefix}`)}),`);
  return `export const LAZY: Record<string, () => Promise<{ BODIES: Array<[string, [number, number, number, number]]> }>> = {
${entries.join("\n")}
};
`;
}
