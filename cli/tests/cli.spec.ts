import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import { type IconifySet, resolveAll, rustName, tsName } from "../../tsx/iconify.ts";
import { find } from "../../tsx/set.ts";
import { dataIndex, dataModule, demoIndex, demoSet } from "../gallery.ts";
import { buildFont, fontProblem, glyphModule, iconModule, idsIn, parseId, type Picked, pick, rustString } from "../generate.ts";
import { glyphContours, signedArea } from "../outline.ts";
import { main } from "../nsh-icons.ts";
import { exportsIn, loadSet, type ManifestEntry, renamedExports } from "../sources.ts";
import { rustModule, type SetMeta, tsModule, tsNames } from "../../tools/set-crate.ts";

const fixtures = join(import.meta.dir, "fixtures");

async function fixtureSet(): Promise<IconifySet> {
  return JSON.parse(await readFile(join(fixtures, "transforms.json"), "utf8"));
}

describe("the resolver", () => {
  test("gives the bodies and boxes Iconify's own iconToSVG gives", async () => {
    const expected = JSON.parse(await readFile(join(fixtures, "transforms.expected.json"), "utf8"));
    expect(resolveAll(await fixtureSet())).toEqual(expected);
  });

  test("names icons for each language", () => {
    expect(tsName("fa7-solid", "arrow-left")).toBe("fa7SolidArrowLeft");
    expect(tsName("lucide", "1k")).toBe("lucide1k");
    expect(rustName("fa7-solid", "arrow-left")).toBe("FA7_SOLID_ARROW_LEFT");
    expect(rustName("4x", "a")).toBe("I_4X_A");
  });
});

describe("generated modules", () => {
  test("list their ids, so add keeps what is there", async () => {
    const set = await fixtureSet();
    const icons = [pick(set, "wide", "test"), pick(set, "arrow-back", "test")];
    const ts = iconModule(icons, "ts");
    expect(idsIn(ts)).toEqual(["fixture:arrow-back", "fixture:wide"]);
    expect(ts).toContain('export const fixtureArrowBack: IconData = {"set":"fixture","name":"arrow-back"');
    const rust = iconModule(icons, "rust");
    expect(rust).toContain("pub const FIXTURE_WIDE: Icon = Icon {");
    expect(rust).toContain("view_box: [0.0_f32, 0.0_f32, 20.0_f32, 10.0_f32]");
  });

  test("Rust strings escape quotes and anything outside ASCII", () => {
    expect(rustString('a"b\\c\né')).toBe('"a\\"b\\\\c\\n\\u{e9}"');
  });

  test("bad ids and unknown names are errors that say what to write", async () => {
    expect(() => parseId("heart")).toThrow("set:name");
    expect(() => pick({ prefix: "x", icons: {} }, "heart", "test")).toThrow("x has no icon `heart`");
  });
});

describe("set crates", () => {
  const meta: SetMeta = { prefix: "fixture", name: "Fixture", license: "MIT", licenseUrl: "https://x", author: "Ada", authorUrl: "", multicolor: false };
  const icon = (name: string) => ({ name, body: `<path d="${name}"/>`, viewBox: [0, 0, 24, 24] as [number, number, number, number] });

  test("hold every icon once for each language", async () => {
    const icons = resolveAll(await fixtureSet());
    const ts = tsModule(meta, icons, tsNames("fixture", icons, new Map()));
    const rust = rustModule(meta, icons);
    expect(exportsIn(ts).map((e) => e.icon.name)).toEqual(icons.map((i) => i.name));
    expect(ts).toContain('export const fixtureWide: IconData = {"set":"fixture","name":"wide"');
    expect(ts).toContain(`INFO: {"prefix":"fixture","name":"Fixture","license":"MIT","author":"Ada","multicolor":false,"total":${icons.length}},`);
    expect(ts).toContain(`ALL: [${icons.map((i) => tsNames("fixture", icons, new Map()).get(i.name)).join(", ")}],`);
    expect(rust).toContain("pub const I_1K: Icon = Icon {");
    expect(rust).toContain(`total: ${icons.length} }`);
    expect(rust.match(/super::/g)).toHaveLength(icons.length);
  });

  test("a clashing name is spelled out, and a name once exported keeps its export", () => {
    const first = tsNames("fixture", [icon("a-1"), icon("a1")], new Map());
    expect(first).toEqual(new Map([["a-1", "fixtureA1"], ["a1", "fixture_a1"]]));
    const pinned = tsNames("fixture", [icon("a-1"), icon("a1")], new Map([["a1", "fixtureA1"]]));
    expect(pinned).toEqual(new Map([["a1", "fixtureA1"], ["a-1", "fixture_a_1"]]));
  });

  test("two names that become one Rust constant are an error naming both", () => {
    expect(() => rustModule(meta, [icon("a-b"), icon("a_b")])).toThrow("`a-b` and `a_b` both become `A_B`");
  });
});

describe("fonts", () => {
  test("refuse strokes and multicolor icons, naming each", async () => {
    const set = await fixtureSet();
    const stroked = { ...pick(set, "arrow", "test"), body: '<path stroke="currentColor" d="M0 0"/>' };
    expect(fontProblem(stroked)).toContain("strokes");
    expect(fontProblem({ ...stroked, body: "<path/>", multicolor: true })).toContain("multicolor");
    expect(fontProblem({ ...stroked, body: '<path stroke="none" d="M0 0"/>' })).toBeUndefined();
    await expect(buildFont([stroked], "T")).rejects.toThrow("fixture:arrow is drawn with strokes");
  });

  test("build a TrueType font and a glyph map from U+E000", async () => {
    const set = await fixtureSet();
    const icons = [pick(set, "wide", "test"), pick(set, "1k", "test")];
    const ttf = await buildFont(icons, "Test");
    expect([...ttf.slice(0, 4)]).toEqual([0, 1, 0, 0]);
    const map = glyphModule(icons, "Test", "../assets/icons.ttf", "ts");
    expect(map).toContain('import family from "../assets/icons.ttf";');
    expect(map).toContain("export const fixture1k: GlyphData = { family, codepoint: 0xe000 };");
    expect(map).toContain("export const fixtureWide: GlyphData = { family, codepoint: 0xe001 };");
    expect(glyphModule(icons, "Test", "icons.ttf", "rust")).toContain("codepoint: '\\u{e001}'");
  });
});

const made = (body: string): Picked => ({ id: "made:up", set: "made", name: "up", body, viewBox: [0, 0, 24, 24], multicolor: false, setName: "made", license: "MIT", source: "test" });

const directions = (icon: Picked) => glyphContours(icon).map((contour) => Math.sign(signedArea(contour)));

describe("glyph outlines", () => {
  test("an even-odd hole is wound the other way, so it stays a hole", () => {
    const ring = made('<path fill-rule="evenodd" d="M2 2h20v20H2z M8 8h8v8H8z"/>');
    expect(directions(ring)).toEqual([1, -1]);
  });

  test("a bundled even-odd icon keeps its check mark", async () => {
    const { set, source } = await loadSet("heroicons");
    const icon = pick(set, "check-circle-20-solid", source);
    expect(icon.body).toContain("evenodd");
    const found = directions(icon);
    expect(found).toContain(1);
    expect(found).toContain(-1);
  });

  test("two shapes are wound alike, so where they overlap stays filled", () => {
    const two = made('<path d="M2 2h10v10H2z"/><path d="M6 6v10h10V6z"/>');
    expect(directions(two)).toEqual([1, 1]);
  });

  test("shapes, transforms and uses become outlines", () => {
    const body = '<defs><rect id="r" width="4" height="4"/></defs><circle cx="12" cy="12" r="3"/><g transform="translate(2 2)"><use href="#r" x="1"/></g>';
    const contours = glyphContours(made(body));
    expect(contours).toHaveLength(2);
    expect(contours[1].start).toEqual([3, 2]);
  });

  test("a clip path around the whole box is left out, and is not painted", () => {
    const body = '<g clip-path="url(#c)"><path d="M2 2h4v4H2z"/></g><defs><clipPath id="c"><path fill="#fff" d="M0 0h24v24H0z"/></clipPath></defs>';
    expect(glyphContours(made(body))).toHaveLength(1);
  });

  test("what a glyph cannot hold is refused by name", () => {
    const refused: [string, string][] = [
      ['<path opacity=".2" d="M0 0h4v4z"/>', "opacity"],
      ['<mask id="m"/><path mask="url(#m)" d="M0 0h4v4z"/>', "mask"],
      ['<path fill="url(#g)" d="M0 0h4v4z"/>', "gradient"],
      ['<circle r="4"><animate attributeName="r" to="0" dur="1s"/></circle>', "animated"],
      ['<g clip-path="url(#c)"><path d="M0 0h24v24z"/></g><clipPath id="c"><path d="M0 0h4v4z"/></clipPath>', "clipped"],
    ];
    for (const [body, reason] of refused) expect(fontProblem(made(body))).toContain(reason);
  });

  test("a font of refused icons names each one and why", async () => {
    await expect(buildFont([made('<path opacity=".5" d="M0 0h4v4z"/>')], "T")).rejects.toThrow("made:up uses opacity");
  });
});

describe("export names", () => {
  test("add names icons as the set's crate does", async () => {
    const { set, source } = await loadSet("lucide");
    const icons = [pick(set, "arrow-down-01", source), pick(set, "arrow-down-0-1", source)];
    const module = iconModule(icons, "ts", { lucide: await renamedExports("lucide") });
    expect(module).toContain("export const lucide_arrow_down_01: IconData");
    expect(module).toContain("export const lucideArrowDown01: IconData");
    const crate = await readFile(join(import.meta.dir, "../../sets/lucide/tsx/index.ts"), "utf8");
    for (const line of module.split("\n").filter((l) => l.startsWith("export const"))) {
      expect(crate).toContain(line.slice(0, line.indexOf("{")));
    }
  });
});

describe("set lookup", () => {
  test("find takes the whole name from a sorted list", () => {
    const icons = ["a", "a-1", "b", "heart"].map((name) => ({ name }));
    expect(icons.map((icon) => find(icons, icon.name))).toEqual(icons);
    expect(find(icons, "c")).toBeUndefined();
    expect(find(icons, "zz")).toBeUndefined();
    expect(find([], "a")).toBeUndefined();
  });
});

describe("a file the CLI did not write", () => {
  test("is not replaced by add or font", async () => {
    const dir = await mkdtemp(join(tmpdir(), "nsh-icons-"));
    const out = join(dir, "icons.ts");
    await writeFile(out, "export const mine = 1;\n");
    await expect(main(["add", "lucide:heart", "--out", out])).rejects.toThrow("not replaced");
    const font = join(dir, "icons.ttf");
    await expect(main(["font", "ph:star-fill", "--out", font, "--map", out])).rejects.toThrow("not replaced");
    expect(await readFile(out, "utf8")).toBe("export const mine = 1;\n");
    expect(existsSync(font)).toBe(false);
    await writeFile(font, "mine");
    await expect(main(["font", "ph:star-fill", "--out", font, "--map", join(dir, "map.ts")])).rejects.toThrow("not replaced");
    expect(await readFile(font, "utf8")).toBe("mine");
  });
});

function tgz(files: Record<string, string>): Uint8Array {
  const entries = Object.entries(files).map(([path, body]) => tarEntry(path, body));
  const tar = new Uint8Array(entries.reduce((n, e) => n + e.length, 0) + 1024);
  let at = 0;
  for (const entry of entries) {
    tar.set(entry, at);
    at += entry.length;
  }
  return gzipSync(tar);
}

function tarEntry(path: string, body: string): Uint8Array {
  const data = new TextEncoder().encode(body);
  const header = new Uint8Array(512);
  const put = (at: number, text: string) => header.set(new TextEncoder().encode(text), at);
  put(0, path);
  put(100, "0000644\0");
  put(124, `${data.length.toString(8).padStart(11, "0")}\0`);
  put(156, "0");
  put(257, "ustar\0");
  put(148, "        ");
  const sum = header.reduce((n, b) => n + b, 0);
  put(148, `${sum.toString(8).padStart(6, "0")}\0 `);
  const entry = new Uint8Array(512 + Math.ceil(data.length / 512) * 512);
  entry.set(header);
  entry.set(data, 512);
  return entry;
}

describe("sources", () => {
  test("a bundled set comes from its crate, pinned, aliases and all", async () => {
    const { set, source } = await loadSet("lucide");
    expect(set.prefix).toBe("lucide");
    expect(source).toStartWith("@iconify/json ");
    expect(set.icons.heart).toMatchObject({ left: 0, top: 0, width: 24, height: 24 });
    expect(set.info?.license?.spdx).toBe("ISC");
    expect(pick(set, "home", source).body).toBe(pick(set, "house", source).body);
  });

  test("any other set comes from its npm package, then the cache", async () => {
    process.env.XDG_CACHE_HOME = await mkdtemp(join(tmpdir(), "nsh-icons-"));
    const icons = JSON.stringify({ prefix: "made-up", icons: { dot: { body: "<circle r=\"1\"/>" } } });
    const asked: string[] = [];
    const tarball = tgz({ "package/icons.json": icons, "package/info.json": JSON.stringify({ name: "Made Up", palette: true, license: { spdx: "MIT" } }) });
    const integrity = `sha512-${createHash("sha512").update(tarball).digest("base64")}`;
    const fetcher = async (url: string) => {
      asked.push(url);
      if (url.endsWith("/latest")) return new TextEncoder().encode(JSON.stringify({ version: "1.0.0", dist: { tarball: "https://x/made-up.tgz", integrity } }));
      return tarball;
    };
    const first = await loadSet("made-up", fetcher);
    expect(first.source).toBe("@iconify-json/made-up 1.0.0");
    expect(first.set.icons.dot.body).toBe('<circle r="1"/>');
    const again = await loadSet("made-up", fetcher);
    for (const loaded of [first, again]) {
      const dot = pick(loaded.set, "dot", loaded.source);
      expect([dot.multicolor, dot.license, dot.setName]).toEqual([true, "MIT", "Made Up"]);
    }
    expect(asked.filter((u) => u.endsWith(".tgz"))).toHaveLength(1);
  });

  test("a download that does not match the registry's hash is refused and not kept", async () => {
    process.env.XDG_CACHE_HOME = await mkdtemp(join(tmpdir(), "nsh-icons-"));
    const meta = { version: "1.0.0", dist: { tarball: "https://x/made-up.tgz", integrity: "sha512-AAAA" } };
    const fetcher = async (url: string) =>
      url.endsWith("/latest") ? new TextEncoder().encode(JSON.stringify(meta)) : tgz({ "package/icons.json": "{}" });
    for (let attempt = 0; attempt < 2; attempt++) await expect(loadSet("made-up", fetcher)).rejects.toThrow("does not match the registry's sha512");
    expect(existsSync(join(process.env.XDG_CACHE_HOME, "supernsh-icons"))).toBe(false);
  });
});

describe("the gallery", () => {
  const entry: ManifestEntry = { prefix: "demo", name: "Demo Set", total: 0, license: "MIT", licenseUrl: "https://opensource.org/license/mit", author: "n", multicolor: false, category: "General", restrictive: false, bundled: true };
  const set: IconifySet = {
    prefix: "demo",
    info: { name: "Demo Set", samples: ["star", "heart"] },
    icons: { heart: { body: '<path d="M0 0h1v1z"/>' }, star: { body: '<circle cx="1" cy="1" r="1"/>' } },
    aliases: { favourite: { parent: "heart" } },
  };

  test("indexes a set: names with aliases, samples, bodies in the same order", () => {
    const resolved = resolveAll(set);
    const demo = demoSet(entry, set, resolved.map((icon) => icon.name));
    expect(demo.names).toEqual(["favourite", "heart", "star"]);
    expect(demo.sampleIcons.map((icon) => icon.name)).toEqual(["star", "heart"]);
    const index = demoIndex([demo], "9.9.9");
    expect(index).toContain('export const VERSION = "9.9.9"');
    expect(index).toContain('license: "MIT",');
    expect(index).toContain('\\"favourite\\",');
    const module = dataModule("demo", "Demo Set", "MIT", "9.9.9", resolved.map((icon) => [icon.body, icon.viewBox]));
    expect(module).toContain("export const BODIES: Array<[body: string, viewBox: [number, number, number, number]]> = JSON.parse(");
    expect(module).toContain('<path d=\\\\\\"M0 0h1v1z\\\\\\"/>');
    expect(module).toContain('<circle cx=\\\\\\"1\\\\\\" cy=\\\\\\"1\\\\\\" r=\\\\\\"1\\\\\\"/>');
    expect(dataIndex(["demo"])).toContain('"demo": () => import("./demo"),');
  });

  test("a set without samples shows its first icons", () => {
    const plain: IconifySet = { prefix: "demo", icons: set.icons };
    const demo = demoSet(entry, plain, resolveAll(plain).map((icon) => icon.name));
    expect(demo.sampleIcons.map((icon) => icon.name)).toEqual(["heart", "star"]);
  });

  test("writes the demo's files from the bundled data, the same bytes twice", async () => {
    const dir = await mkdtemp(join(tmpdir(), "nsh-icons-"));
    expect(await main(["gallery", "--out", dir, "--sets", "lucide"])).toBe(0);
    const index = await readFile(join(dir, "src/demo-index.ts"), "utf8");
    expect(index).toContain('prefix: "lucide"');
    expect(await readFile(join(dir, "src/data/lucide.ts"), "utf8")).toContain("export const BODIES:");
    expect(await readFile(join(dir, "src/data/index.ts"), "utf8")).toContain('"lucide": () => import("./lucide"),');
    expect(await readFile(join(dir, "src/icon-font.ts"), "utf8")).toContain("export const phHeartFill: GlyphData");
    const again = await mkdtemp(join(tmpdir(), "nsh-icons-"));
    await main(["gallery", "--out", again, "--sets", "lucide"]);
    for (const file of ["src/demo-index.ts", "src/data/index.ts", "src/data/lucide.ts", "src/icon-font.ts"]) {
      expect(await readFile(join(again, file), "utf8")).toBe(await readFile(join(dir, file), "utf8"));
    }
  });

  test("refuses a set without a crate", async () => {
    await expect(main(["gallery", "--sets", "made-up"])).rejects.toThrow("no crate bundles made-up");
  });
});

describe("the command line", () => {
  test("add writes a module and adds to it on the next call", async () => {
    const dir = await mkdtemp(join(tmpdir(), "nsh-icons-"));
    const out = join(dir, "icons.ts");
    expect(await main(["add", "lucide:heart", "--out", out])).toBe(0);
    expect(await main(["add", "lucide:star", "--out", out])).toBe(0);
    expect(idsIn(await readFile(out, "utf8"))).toEqual(["lucide:heart", "lucide:star"]);
  });

  test("an unknown command is an error, and no command prints usage", async () => {
    await expect(main(["frobnicate"])).rejects.toThrow("no command `frobnicate`");
    expect(await main(["--help"])).toBe(0);
  });
});
