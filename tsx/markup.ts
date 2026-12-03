export interface SvgParts {
  body: string;
  viewBox: readonly number[];
}

export function svgMarkup(icon: SvgParts): string {
  const [left, top, width, height] = icon.viewBox;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${left} ${top} ${width} ${height}" width="${width}" height="${height}">${icon.body}</svg>`;
}

export function svgDataUri(icon: SvgParts): string {
  return `data:image/svg+xml,${encodeURIComponent(svgMarkup(icon))}`;
}
