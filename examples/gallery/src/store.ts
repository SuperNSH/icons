import { Clipboard, announce, computed, platform, signal, token, windowSize, type WebViewRef } from "nsh";
import type { IconData } from "supernsh-icons";
import { GalleryExport } from "gallery-export";
import { rustConst, tsName } from "supernsh-icons/iconify";
import { svgMarkup } from "supernsh-icons/markup";
import { SETS, type DemoSet } from "./demo-index";
import { LAZY } from "./data/index";
import { toast } from "./ui/toast";

const SUFFIXES = ["bold", "bulk", "duotone", "fill", "filled", "light", "line", "outline", "regular", "rounded", "sharp", "solid", "thin", "twotone"];

const PRESETS = ["#4f46e5", "#dc2626", "#16a34a", "#f59e0b", "#0ea5e9"];
const RESULT_CAP = 3000;
const SIDEBAR_WIDTH = 256;
const DETAIL_WIDTH = 384;
const STAGE_PADDING = 24;

export type Canvas = "theme" | "light" | "dark";

const query = signal("");
const pickedSet = signal<DemoSet | null>(null);
const suffix = signal<string | null>(null);
const active = signal<{ icon: IconData; meta: DemoSet } | null>(null);
const size = signal(28);
const tint = signal<string | null>(null);
const customTint = signal(PRESETS[0]);
const canvas = signal<Canvas>("theme");
const sidebarOpen = signal(false);
const loaded = signal(0);

const CANVAS = {
  theme: { field: "bg-background", muted: "text-muted-foreground", ink: "text-foreground", hover: "hover:bg-foreground/5" },
  light: { field: "bg-canvas-light", muted: "text-canvas-light-muted", ink: "text-canvas-light-foreground", hover: "hover:bg-canvas-light-foreground/5" },
  dark: { field: "bg-canvas-dark", muted: "text-canvas-dark-muted", ink: "text-canvas-dark-foreground", hover: "hover:bg-canvas-dark-foreground/5" },
} as const;
const PREVIEW = {
  theme: "border-border bg-card",
  light: "border-canvas-light-border bg-canvas-light",
  dark: "border-canvas-dark-border bg-canvas-dark",
} as const;
const INK: Record<Canvas, "foreground" | "canvas-light-foreground" | "canvas-dark-foreground"> = {
  theme: "foreground",
  light: "canvas-light-foreground",
  dark: "canvas-dark-foreground",
};

export const queryText = () => query();
export const currentSet = () => pickedSet();
export const activeIcon = () => active();
export const iconSize = () => size();
export const tintPicked = () => tint();
export const customColor = () => customTint();
export const canvasMode = () => canvas();
export const isSidebarOpen = () => sidebarOpen();
export const surface = computed(() => CANVAS[canvas()]);
export const previewFrame = computed(() => PREVIEW[canvas()]);
export const ink = computed(() => tint() ?? token(INK[canvas()]));
export const presets = PRESETS;

const cache = new Map<string, IconData[]>();

async function iconsOf(meta: DemoSet): Promise<IconData[]> {
  const hit = cache.get(meta.prefix);
  if (hit) return hit;
  const { BODIES } = await LAZY[meta.prefix]();
  const icons = meta.names.map((name, at) => ({ set: meta.prefix, name, body: BODIES[at][0], viewBox: BODIES[at][1], multicolor: meta.multicolor }));
  cache.set(meta.prefix, icons);
  loaded.update((n) => n + 1);
  return icons;
}

function byName(meta: DemoSet, name: string): IconData | undefined {
  const icons = cache.get(meta.prefix);
  if (!icons) return undefined;
  let low = 0;
  let high = icons.length - 1;
  while (low <= high) {
    const mid = (low + high) >> 1;
    const found = icons[mid];
    if (found.name === name) return found;
    if (found.name < name) low = mid + 1;
    else high = mid - 1;
  }
  return undefined;
}

export function baseName(name: string): string {
  let base = name;
  let stripped = true;
  while (stripped) {
    stripped = false;
    for (const ending of SUFFIXES) {
      if (base.length > ending.length + 1 && base.endsWith(`-${ending}`)) {
        base = base.slice(0, base.length - ending.length - 1);
        stripped = true;
      }
    }
  }
  return base;
}

const terms = computed(() => query().toLowerCase().split(/\s+/).filter(Boolean));
const matches = (name: string, want: string[]) => want.every((term) => name.includes(term));

export const suffixCounts = computed(() => {
  const meta = pickedSet();
  if (!meta) return [];
  return SUFFIXES.map((ending) => ({ token: ending, count: meta.names.filter((name) => name.endsWith(`-${ending}`)).length })).filter((chip) => chip.count > 0 && chip.count < meta.names.length);
});
export const tiles = computed(() => {
  void loaded();
  const meta = pickedSet();
  if (!meta) return [];
  const want = terms();
  const names = suffix() ? meta.names.filter((name) => name.endsWith(`-${suffix()}`)) : meta.names;
  const matched = want.length ? names.filter((name) => matches(name, want)) : names;
  return matched.slice(0, RESULT_CAP).map((name) => ({ meta, name, icon: byName(meta, name) }));
});
function nearest(names: string[], want: string[]): string[] {
  const leads = names.filter((name) => name.startsWith(want[0])).slice(0, 4);
  return leads.length < 4 ? [...leads, ...names.filter((name) => !name.startsWith(want[0])).slice(0, 4 - leads.length)] : leads;
}
export const setHits = computed(() => {
  const want = terms();
  if (pickedSet() || !want.length) return [];
  return SETS.map((meta) => {
    const found = meta.names.filter((name) => matches(name, want));
    return { meta, count: found.length, names: nearest(found, want) };
  })
    .filter((hit) => hit.count > 0)
    .sort((a, b) => b.count - a.count);
});
export const siblings = computed(() => {
  void loaded();
  const current = active();
  if (!current) return [];
  const base = baseName(current.icon.name);
  return current.meta.names
    .filter((name) => name !== current.icon.name && baseName(name) === base)
    .map((name) => byName(current.meta, name))
    .filter((icon): icon is IconData => icon !== undefined)
    .slice(0, 12);
});
export const isActive = (set: string, name: string) => active()?.icon.set === set && active()?.icon.name === name;
export const hasQuery = () => terms().length > 0;
export const isCapped = () => tiles().length >= RESULT_CAP;
export const capLabel = () => `Showing the first ${RESULT_CAP.toLocaleString()}. Search to narrow.`;

export const narrow = computed(() => windowSize().width < 900);
export const wide = computed(() => windowSize().width >= 1200);
export const roomy = computed(() => windowSize().width >= 640);
export const toolbarRows = computed(() => windowSize().width < 1100);
const stageWidth = computed(() => windowSize().width - (narrow() ? 0 : SIDEBAR_WIDTH) - (wide() && pickedSet() ? DETAIL_WIDTH : 0));
export const columns = computed(() => Math.max(3, Math.floor((stageWidth() - STAGE_PADDING) / 104)));
export const homeColumns = computed(() => Math.min(6, Math.max(2, Math.floor((stageWidth() - STAGE_PADDING) / 190))));
export const total = SETS.reduce((sum, meta) => sum + meta.names.length, 0);

export function setQuery(text: string) {
  query.set(text);
}

export function clearSearch() {
  query.set("");
  suffix.set(null);
}

export function setSuffix(ending: string | null) {
  suffix.set(ending);
}

export const suffixChosen = () => suffix();

export function setSize(points: number) {
  size.set(points);
}

export function setTint(hex: string | null) {
  tint.set(hex);
}

export function setCustomColor(hex: string) {
  customTint.set(hex);
}

export function setCanvas(mode: Canvas) {
  canvas.set(mode);
}

export function loadBodies(meta: DemoSet) {
  void iconsOf(meta);
}

export function openSidebar() {
  sidebarOpen.set(true);
}

export function closeSidebar() {
  sidebarOpen.set(false);
}

export async function openSet(meta: DemoSet) {
  pickedSet.set(meta);
  suffix.set(null);
  active.set(null);
  sidebarOpen.set(false);
  await iconsOf(meta);
}

export async function openIcon(meta: DemoSet, name: string) {
  await iconsOf(meta);
  const icon = byName(meta, name);
  if (icon) active.set({ icon, meta });
}

export async function jumpToIcon(meta: DemoSet, name: string) {
  await openSet(meta);
  await openIcon(meta, name);
}

export function closeDetail() {
  active.set(null);
}

export function showAllSets() {
  pickedSet.set(null);
  active.set(null);
  sidebarOpen.set(false);
}

const studioOpen = signal(false);
export const isStudioOpen = () => studioOpen();
export const studioIcon = computed(() => {
  const current = studioOpen() ? active() : null;
  return current ? [current] : [];
});
export function openStudio() {
  if (active()) studioOpen.set(true);
}
export function closeStudio() {
  studioOpen.set(false);
}

export function tsSnippet(icon: IconData): string {
  const ident = SETS.find((set) => set.prefix === icon.set)?.renamed[icon.name] ?? tsName(icon.set, icon.name);
  return `import { Icon } from "supernsh-icons";\nimport { ${ident} } from "supernsh-icons-${icon.set}";\n\n<Icon icon={${ident}} size={${size()}}${tint() ? ` color="${tint()}"` : ""} label="${baseName(icon.name)}" />`;
}

export function rustSnippet(icon: IconData): string {
  const module = icon.set.replace(/-/g, "_");
  return `use supernsh_icons::icon;\nuse supernsh_icons_${module} as ${module};\n\nicon(${module}::${rustConst(icon.name)}).size(px(${size()}.0))`;
}

const copied = signal<string | null>(null);
let copiedTimer: number | undefined;

export function copy(id: string, text: string) {
  Clipboard.writeText(text).then(
    () => {
      copied.set(id);
      announce("Copied");
      clearTimeout(copiedTimer);
      copiedTimer = setTimeout(() => copied.set(null), 1600);
    },
    () => toast("Couldn’t copy. The clipboard is unavailable."),
  );
}
export const isCopied = (id: string) => copied() === id;

export const exactCopies = (icon: IconData) => [
  { id: "copy-svg", label: "SVG markup", text: svgMarkup(icon) },
  { id: "copy-add", label: "install commands", text: `nsh add supernsh-icons\nnsh add supernsh-icons-${icon.set}` },
];

export const isWeb = platform.os === "web";

let downloader: WebViewRef | null = null;
export function setDownloader(node: WebViewRef) {
  downloader = node;
}

const exporter = new GalleryExport();

export function downloaded(reply: string) {
  const { name, saved } = JSON.parse(reply) as { name: string; saved: boolean };
  toast(saved ? `Saved ${name}` : `Could not save ${name}`);
}

export function download(name: string, text: string, mime: string, bitmap?: { size: number; quality?: number; base?: string }) {
  if (!isWeb) {
    const job = { name, svg: text, size: bitmap?.size ?? 0, quality: Math.round((bitmap?.quality ?? 1) * 100), base: bitmap?.base ?? "" };
    exporter.save(job).then(
      (saved) => saved && toast(`Saved ${name}`),
      () => toast(`Could not save ${name}`),
    );
    return;
  }
  if (!downloader) {
    toast(`Could not save ${name}`);
    return;
  }
  downloader.postMessage(
    JSON.stringify({
      kind: "download",
      name,
      text,
      mime,
      width: bitmap?.size ?? 0,
      height: bitmap?.size ?? 0,
      quality: bitmap?.quality,
      base: bitmap?.base,
    }),
  );
  toast(`Saving ${name}`);
}
