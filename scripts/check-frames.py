import struct
import sys
import zlib
from pathlib import Path


def read_png(path):
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a PNG"
    at, compressed, header = 8, b"", None
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at : at + 8])
        chunk = data[at + 8 : at + 8 + length]
        if kind == b"IHDR":
            header = struct.unpack(">IIBBBBB", chunk)
        if kind == b"IDAT":
            compressed += chunk
        at += 12 + length
    width, height, depth, color, _, _, interlace = header
    assert depth in (8, 16) and color in (2, 6) and interlace == 0, f"{path}: unexpected PNG {header}"
    step = (3 if color == 2 else 4) * depth // 8
    stride = width * step
    raw = zlib.decompress(compressed)
    rows, previous = [], bytearray(stride)
    for y in range(height):
        start = y * (stride + 1)
        kind, row = raw[start], bytearray(raw[start + 1 : start + 1 + stride])
        for i in range(stride):
            left = row[i - step] if i >= step else 0
            up = previous[i]
            corner = previous[i - step] if i >= step else 0
            if kind == 1:
                row[i] = (row[i] + left) & 255
            elif kind == 2:
                row[i] = (row[i] + up) & 255
            elif kind == 3:
                row[i] = (row[i] + (left + up) // 2) & 255
            elif kind == 4:
                estimate = left + up - corner
                distances = (abs(estimate - left), abs(estimate - up), abs(estimate - corner))
                row[i] = (row[i] + (left, up, corner)[distances.index(min(distances))]) & 255
        rows.append(row)
        previous = row
    sample = depth // 8
    return width, height, lambda x, y: tuple(rows[y][x * step + c * sample] for c in range(3))


class Frame:
    def __init__(self, path):
        self.name = path.name
        self.width, self.height, self.pixel = read_png(path)
        found = [
            (x, y)
            for y in range(self.height)
            for x in range(self.width)
            if (lambda r, g, b: r > 200 and b > 200 and g < 90)(*self.pixel(x, y))
        ]
        assert found, f"{self.name}: no marker was drawn"
        left, top = min(x for x, _ in found), min(y for _, y in found)
        self.scale = (max(x for x, _ in found) - left + 1) / 16
        self.left, self.top = left - 16 * self.scale, top - 80 * self.scale

    def cell(self, column, row):
        x0 = round(self.left + (16 + column * 80) * self.scale)
        y0 = round(self.top + (112 + row * 80) * self.scale)
        side = round(64 * self.scale)
        return [[self.pixel(x0 + x, y0 + y) for x in range(side)] for y in range(side)]


def ink(cell):
    return [p for line in cell for p in line if 255 - min(p) > 100]


def coverage(cell):
    return len(ink(cell)) / (len(cell) * len(cell[0]))


def red(cell):
    strong = [p for p in ink(cell) if 255 - min(p) > 160]
    return bool(strong) and sum(1 for r, g, b in strong if r > 170 and g < 110 and b < 110) / len(strong) > 0.9


def differs(a, b):
    total = sum(1 for x, y in zip(a, b) for p, q in zip(x, y) if max(abs(i - j) for i, j in zip(p, q)) > 60)
    return total / (len(a) * len(a[0]))


def main(folder, still):
    start, mid, end = (Frame(Path(folder) / f"frame-{name}.png") for name in ("start", "mid", "end"))
    failures = []

    def check(ok, what):
        print(("ok    " if ok else "FAIL  ") + what)
        if not ok:
            failures.append(what)

    def tinted(name, column, row, low, high):
        cell = end.cell(column, row)
        share = coverage(cell)
        check(low < share < high, f"{name}: ink covers {share:.3f}, wanted {low}..{high}")
        check(red(cell), f"{name}: drawn in the inherited text color")

    tinted("line-md:home", 0, 0, 0.08, 0.5)
    tinted("line-md:menu", 1, 0, 0.05, 0.4)
    tinted("line-md:beer", 2, 0, 0.05, 0.6)
    tinted("line-md:check-all", 3, 0, 0.02, 0.5)
    tinted("radix-icons:panel-bottom", 3, 1, 0.05, 0.7)
    tinted("Rust icon(line-md:beer)", 0, 2, 0.05, 0.6)

    def changed(column, row):
        cells = [frame.cell(column, row) for frame in (start, mid, end)]
        return max(differs(cells[0], cells[1]), differs(cells[1], cells[2]), differs(cells[0], cells[2]))

    if still:
        for name, column, row in (("line-md:home", 0, 0), ("line-md:menu", 1, 0), ("line-md:beer", 2, 0), ("line-md:check-all", 3, 0), ("svg-spinners:pulse", 1, 1)):
            share = changed(column, row)
            check(share < 0.002, f"{name} stands still: {share:.3f} of pixels changed between frames")
    else:
        home = coverage(end.cell(0, 0))
        first = coverage(start.cell(0, 0))
        check(first < 0.6 * home, f"line-md:home draws itself in: {first:.3f} at the start, {home:.3f} at the end")
        half = differs(mid.cell(0, 0), end.cell(0, 0))
        check(half > 0.02, f"line-md:home is part drawn half way: {half:.3f} of pixels differ from the end")
        moved = changed(1, 1)
        check(moved > 0.02, f"svg-spinners:pulse moves: {moved:.3f} of pixels changed between frames")

    flag = end.cell(0, 1)
    side = len(flag)
    corner, center = flag[2][2], flag[side // 2][side // 2]
    check(min(corner) > 235, f"circle-flags:jp is round: corner pixel {corner}")
    check(center[0] > 170 and center[1] < 60, f"circle-flags:jp keeps its colors: center pixel {center}")

    gradient = end.cell(2, 1)
    soft = [p for line in gradient for p in line if 255 - min(p) > 30]
    check(len(soft) / side**2 > 0.05, "mingcute:loading-line is drawn")
    check(all(r > 150 and r >= g + 20 for r, g, b in soft if 255 - min((r, g, b)) > 60), "mingcute:loading-line takes the text color, not black")

    if failures:
        sys.exit(f"{len(failures)} checks failed")


main(sys.argv[1], "--still" in sys.argv[2:])
