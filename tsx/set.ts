export interface IconSet {
  prefix: string;
  name: string;
  license: string;
  author: string;
  multicolor: boolean;
  total: number;
}

export function find<T extends { name: string }>(icons: readonly T[], name: string): T | undefined {
  let low = 0;
  let high = icons.length;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (icons[middle].name < name) low = middle + 1;
    else high = middle;
  }
  return icons[low]?.name === name ? icons[low] : undefined;
}
