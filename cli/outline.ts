import { SVGPathData, SVGShapes } from "svg-pathdata";

type Point = [number, number];
type Matrix = [number, number, number, number, number, number];

interface Contour {
  start: Point;
  segments: number[][];
}

interface Shape {
  evenOdd: boolean;
  contours: Contour[];
}

interface Element {
  tag: string;
  attrs: Record<string, string>;
  children: Element[];
}

interface Inherited {
  matrix: Matrix;
  fill: string;
  rule: string;
  opacity: number;
  fillOpacity: number;
  depth: number;
}

export interface Drawable {
  body: string;
  viewBox: readonly number[];
}

export class GlyphProblem extends Error {}

const IDENTITY: Matrix = [1, 0, 0, 1, 0, 0];
const CURVE_STEPS = 16;
const SAMPLES = 64;
const MOST_MISMATCHED_SAMPLES = 2;
const MAX_USE_DEPTH = 16;
const UNPAINTED = new Set(["defs", "clipPath", "mask", "linearGradient", "radialGradient", "pattern", "symbol", "marker", "title", "desc", "metadata", "style", "line"]);
const ANIMATIONS = new Set(["animate", "animateTransform", "animateMotion", "set"]);

function parse(body: string): Element {
  const root: Element = { tag: "svg", attrs: {}, children: [] };
  const open = [root];
  const tags = /<(\/?)([a-zA-Z][\w:.-]*)((?:\s+[\w:.-]+\s*=\s*(?:"[^"]*"|'[^']*'))*)\s*(\/?)>/g;
  for (const [, closing, tag, rest, empty] of body.replace(/<!--[\s\S]*?-->/g, "").matchAll(tags)) {
    if (closing) {
      if (open.length > 1) open.pop();
      continue;
    }
    const attrs: Record<string, string> = {};
    for (const [, key, double, single] of rest.matchAll(/([\w:.-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')/g)) attrs[key] = double ?? single;
    for (const declaration of (attrs.style ?? "").split(";")) {
      const [key, value] = declaration.split(":").map((part) => part.trim());
      if (key && value) attrs[key] = value;
    }
    const element: Element = { tag, attrs, children: [] };
    open[open.length - 1].children.push(element);
    if (!empty) open.push(element);
  }
  return root;
}

function index(element: Element, ids = new Map<string, Element>()): Map<string, Element> {
  if (element.attrs.id) ids.set(element.attrs.id, element);
  for (const child of element.children) index(child, ids);
  return ids;
}

function multiply([a, b, c, d, e, f]: Matrix, [g, h, i, j, k, l]: Matrix): Matrix {
  return [a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f];
}

function transformOf(value: string | undefined): Matrix {
  let matrix = IDENTITY;
  for (const [, name, list] of (value ?? "").matchAll(/(\w+)\s*\(([^)]*)\)/g)) {
    const n = list.split(/[\s,]+/).filter(Boolean).map(Number);
    const radians = ((n[0] ?? 0) * Math.PI) / 180;
    let step: Matrix;
    if (name === "matrix") step = n as Matrix;
    else if (name === "translate") step = [1, 0, 0, 1, n[0] ?? 0, n[1] ?? 0];
    else if (name === "scale") step = [n[0] ?? 1, 0, 0, n[1] ?? n[0] ?? 1, 0, 0];
    else if (name === "skewX") step = [1, 0, Math.tan(radians), 1, 0, 0];
    else if (name === "skewY") step = [1, Math.tan(radians), 0, 1, 0, 0];
    else if (name === "rotate") {
      const [cx, cy] = [n[1] ?? 0, n[2] ?? 0];
      const turn: Matrix = [Math.cos(radians), Math.sin(radians), -Math.sin(radians), Math.cos(radians), 0, 0];
      step = multiply(multiply([1, 0, 0, 1, cx, cy], turn), [1, 0, 0, 1, -cx, -cy]);
    } else throw new GlyphProblem(`uses the transform \`${name}\`, which the font builder does not read`);
    matrix = multiply(matrix, step);
  }
  return matrix;
}

function geometry({ tag, attrs }: Element): SVGPathData | undefined {
  const n = (key: string) => Number.parseFloat(attrs[key] ?? "0") || 0;
  switch (tag) {
    case "path":
      return attrs.d ? new SVGPathData(attrs.d) : undefined;
    case "rect": {
      if (!n("width") || !n("height")) return undefined;
      const rx = attrs.rx === undefined ? n("ry") : n("rx");
      const ry = attrs.ry === undefined ? rx : n("ry");
      return SVGShapes.createRect(n("x"), n("y"), n("width"), n("height"), rx, ry);
    }
    case "circle":
      return n("r") ? SVGShapes.createEllipse(n("r"), n("r"), n("cx"), n("cy")) : undefined;
    case "ellipse":
      return n("rx") && n("ry") ? SVGShapes.createEllipse(n("rx"), n("ry"), n("cx"), n("cy")) : undefined;
    case "polygon":
    case "polyline": {
      const points = (attrs.points ?? "").split(/[\s,]+/).filter(Boolean).map(Number);
      return points.length >= 6 ? SVGShapes.createPolygon(points) : undefined;
    }
    default:
      return undefined;
  }
}

function contoursOf(path: SVGPathData, matrix: Matrix): Contour[] {
  const commands = path.toAbs().normalizeHVZ(false).normalizeST().qtToC().aToC().matrix(...matrix).commands;
  const contours: Contour[] = [];
  let contour: Contour | undefined;
  let start: Point = [0, 0];
  const keep = () => {
    if (contour && contour.segments.length) contours.push(contour);
    contour = undefined;
  };
  for (const command of commands) {
    if (command.type === SVGPathData.MOVE_TO) {
      keep();
      start = [command.x, command.y];
      contour = { start, segments: [] };
    } else if (command.type === SVGPathData.CLOSE_PATH) {
      keep();
    } else if (command.type === SVGPathData.LINE_TO) {
      contour ??= { start, segments: [] };
      contour.segments.push([command.x, command.y]);
    } else if (command.type === SVGPathData.CURVE_TO) {
      contour ??= { start, segments: [] };
      contour.segments.push([command.x1, command.y1, command.x2, command.y2, command.x, command.y]);
    }
  }
  keep();
  return contours;
}

function flatten({ start, segments }: Contour): Point[] {
  const points: Point[] = [start];
  for (const segment of segments) {
    const [x0, y0] = points[points.length - 1];
    if (segment.length === 2) {
      points.push([segment[0], segment[1]]);
      continue;
    }
    const [x1, y1, x2, y2, x, y] = segment;
    for (let step = 1; step <= CURVE_STEPS; step++) {
      const t = step / CURVE_STEPS;
      const u = 1 - t;
      const [a, b, c, d] = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t];
      points.push([a * x0 + b * x1 + c * x2 + d * x, a * y0 + b * y1 + c * y2 + d * y]);
    }
  }
  return points;
}

function winding(polygons: Point[][], [x, y]: Point): number {
  let turns = 0;
  for (const points of polygons) {
    for (let at = 0; at < points.length; at++) {
      const [ax, ay] = points[at];
      const [bx, by] = points[(at + 1) % points.length];
      if (ay <= y === by <= y) continue;
      if (ax + ((y - ay) / (by - ay)) * (bx - ax) > x) turns += by > ay ? 1 : -1;
    }
  }
  return turns;
}

export function signedArea(contour: Contour): number {
  const points = flatten(contour);
  return points.reduce((sum, [x, y], at) => {
    const [nx, ny] = points[(at + 1) % points.length];
    return sum + (x * ny - nx * y) / 2;
  }, 0);
}

function reversed({ start, segments }: Contour): Contour {
  const ends: Point[] = [start, ...segments.map((s) => [s[s.length - 2], s[s.length - 1]] as Point)];
  const back = segments.map((s, at) => (s.length === 2 ? [...ends[at]] : [s[2], s[3], s[0], s[1], ...ends[at]])).reverse();
  return { start: ends[ends.length - 1], segments: back };
}

function byDepth(contours: Contour[]): Contour[] {
  const polygons = contours.map(flatten);
  return contours.map((contour, at) => {
    const points = polygons[at];
    const others = polygons.filter((_, other) => other !== at);
    const probes = [0, 1, 2].map((third) => {
      const i = Math.floor((third * points.length) / 3);
      const [ax, ay] = points[i];
      const [bx, by] = points[(i + 1) % points.length];
      return [(ax + bx) / 2, (ay + by) / 2] as Point;
    });
    const nested = probes.map((probe) => others.filter((other) => winding([other], probe) !== 0).length).sort((a, b) => a - b)[1];
    return signedArea(contour) >= 0 === (nested % 2 === 0) ? contour : reversed(contour);
  });
}

function oriented(shape: Shape): Contour[] {
  if (shape.evenOdd) return byDepth(shape.contours);
  const area = shape.contours.reduce((sum, contour) => sum + signedArea(contour), 0);
  return area >= 0 ? shape.contours : shape.contours.map(reversed);
}

function sameFill(shapes: Shape[], contours: Contour[], [left, top, width, height]: readonly number[]): boolean {
  const wanted = shapes.map((shape) => ({ evenOdd: shape.evenOdd, polygons: shape.contours.map(flatten) }));
  const written = contours.map(flatten);
  let mismatched = 0;
  for (let row = 0; row < SAMPLES; row++) {
    for (let column = 0; column < SAMPLES; column++) {
      const point: Point = [left + ((column + 0.4137) * width) / SAMPLES, top + ((row + 0.5279) * height) / SAMPLES];
      const inside = wanted.some(({ evenOdd, polygons }) => {
        const turns = winding(polygons, point);
        return evenOdd ? Math.abs(turns) % 2 === 1 : turns !== 0;
      });
      if (inside !== (winding(written, point) !== 0)) mismatched++;
    }
  }
  return mismatched <= MOST_MISMATCHED_SAMPLES;
}

function covers(clip: Element, matrix: Matrix, [left, top, width, height]: readonly number[]): boolean {
  const polygons = clip.children.flatMap((child) => {
    const path = geometry(child);
    return path ? contoursOf(path, multiply(matrix, multiply(transformOf(clip.attrs.transform), transformOf(child.attrs.transform)))).map(flatten) : [];
  });
  const inset = 0.01;
  return Array.from({ length: 81 }, (_, at) => [at % 9, Math.floor(at / 9)]).every(([column, row]) => {
    const along = (i: number) => inset + ((1 - 2 * inset) * i) / 8;
    return winding(polygons, [left + along(column) * width, top + along(row) * height]) !== 0;
  });
}

function collect(element: Element, outer: Inherited, ids: Map<string, Element>, viewBox: readonly number[], shapes: Shape[]) {
  const { tag, attrs } = element;
  if (ANIMATIONS.has(tag)) throw new GlyphProblem("is animated, and a glyph is still");
  if (UNPAINTED.has(tag)) return;
  if (attrs.display === "none" || attrs.visibility === "hidden") return;
  if (tag === "text" || tag === "image") throw new GlyphProblem(`holds ${tag}, and a glyph holds outlines only`);
  if (attrs.mask && attrs.mask !== "none") throw new GlyphProblem("is drawn through a mask, which a glyph cannot hold");
  if (attrs.filter && attrs.filter !== "none") throw new GlyphProblem("uses a filter, which a glyph cannot hold");
  const state: Inherited = {
    matrix: multiply(outer.matrix, transformOf(attrs.transform)),
    fill: attrs.fill && attrs.fill !== "inherit" ? attrs.fill : outer.fill,
    rule: attrs["fill-rule"] && attrs["fill-rule"] !== "inherit" ? attrs["fill-rule"] : outer.rule,
    opacity: outer.opacity * Number(attrs.opacity ?? 1),
    fillOpacity: Number(attrs["fill-opacity"] ?? outer.fillOpacity),
    depth: outer.depth,
  };
  const clip = /^url\(#(.+)\)$/.exec(attrs["clip-path"] ?? "")?.[1];
  if (clip) {
    const found = ids.get(clip);
    if (!found || !covers(found, state.matrix, viewBox)) throw new GlyphProblem("is clipped, which a glyph cannot hold");
  }
  if (tag === "use") {
    const target = ids.get((attrs.href ?? attrs["xlink:href"] ?? "").slice(1));
    if (!target || state.depth >= MAX_USE_DEPTH) throw new GlyphProblem("has a `use` that points nowhere");
    const moved = multiply(state.matrix, [1, 0, 0, 1, Number(attrs.x ?? 0), Number(attrs.y ?? 0)]);
    collect(target, { ...state, matrix: moved, depth: state.depth + 1 }, ids, viewBox, shapes);
    return;
  }
  for (const child of element.children) collect(child, state, ids, viewBox, shapes);
  const path = geometry(element);
  if (!path || state.fill === "none") return;
  const alpha = state.opacity * state.fillOpacity;
  if (alpha === 0) return;
  if (state.fill.startsWith("url(")) throw new GlyphProblem("is painted with a gradient or a pattern, and a glyph has one color");
  if (alpha < 1) throw new GlyphProblem("uses opacity, and a glyph is solid");
  const contours = contoursOf(path, state.matrix);
  if (contours.length) shapes.push({ evenOdd: state.rule === "evenodd", contours });
}

export function glyphContours(icon: Drawable): Contour[] {
  const root = parse(icon.body);
  const shapes: Shape[] = [];
  const state: Inherited = { matrix: IDENTITY, fill: "currentColor", rule: "nonzero", opacity: 1, fillOpacity: 1, depth: 0 };
  collect(root, state, index(root), icon.viewBox, shapes);
  const contours = shapes.flatMap(oriented);
  if (!sameFill(shapes, contours, icon.viewBox)) throw new GlyphProblem("has outlines that cross, which a glyph cannot fill the same way");
  return contours;
}

export function pathData(contours: Contour[]): string {
  const n = (value: number) => String(Math.round(value * 10_000) / 10_000);
  return contours
    .map(({ start, segments }) => `M${start.map(n).join(" ")}${segments.map((s) => `${s.length === 2 ? "L" : "C"}${s.map(n).join(" ")}`).join("")}Z`)
    .join("");
}
