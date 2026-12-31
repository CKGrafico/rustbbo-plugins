"""Shows an icon as a player sees it and says what is wrong: `python look.py images/icon.png look.png`.

The picture has the icon enlarged over a light and a dark ground, in its real size, and beside the ones of `references/examples.py`.
"""

import struct
import sys
import zlib
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "references"))

from examples import ICONS
from pixels import write_png

SIZE = 40
SMALLEST = 32
LARGEST = 16 << 10
MOST_COLORS = 32
# Two colours that touch and are nearer than this are a gradient and not another tone.
NEAR = 14
SOFTEST = 0.05
DARK = 95
LEAST_OUTLINE = 0.85
LEAST_FILLED = 34
FARTHEST = 2
# A blurred edge has a few pixels of each transparency. A thing that is drawn see-through has many of the same one.
LEAST_SEE_THROUGH = 20
MOST_LOOSE = 12
SIDES = ((1, 0), (-1, 0), (0, 1), (0, -1))
AROUND = [(x, y) for x in (-1, 0, 1) for y in (-1, 0, 1) if x or y]


def read_png(path):
    data = Path(path).read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        sys.exit(f"{path} is not a PNG")
    at, body, palette, clear = 8, b"", b"", b""
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at:at + 8])
        part = data[at + 8:at + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlaced = struct.unpack(">IIBBBBB", part)
        elif kind == b"PLTE":
            palette = part
        elif kind == b"tRNS":
            clear = part
        elif kind == b"IDAT":
            body += part
        at += length + 12
    parts = {2: 3, 3: 1, 6: 4}.get(color)
    if parts is None or interlaced or (depth != 8 and color != 3):
        sys.exit(f"{path}: save it as a PNG of 8 bits with transparency (RGBA)")
    raw, line = zlib.decompress(body), (width * parts * depth + 7) // 8
    rows, above = [], bytearray(line)
    for y in range(height):
        start = y * (line + 1)
        way, now = raw[start], bytearray(raw[start + 1:start + 1 + line])
        for x in range(line):
            left, up = now[x - parts] if x >= parts else 0, above[x]
            corner = above[x - parts] if x >= parts else 0
            if way == 4:
                far = [abs(up - corner), abs(left - corner), abs(left + up - 2 * corner)]
                guess = (left, up, corner)[far.index(min(far))]
            else:
                guess = (0, left, up, (left + up) // 2)[way]
            now[x] = (now[x] + guess) & 255
        above = now
        if color == 3:
            places = [now[x * depth // 8] >> (8 - depth - x * depth % 8) & (1 << depth) - 1 for x in range(width)]
            rows.append([(*palette[3 * p:3 * p + 3], clear[p] if p < len(clear) else 255) for p in places])
        else:
            rows.append([(*now[x:x + 3], now[x + 3] if parts == 4 else 255) for x in range(0, line, parts)])
    return rows


def light(pixel):
    return (pixel[0] * 299 + pixel[1] * 587 + pixel[2] * 114) // 1000


def troubles(rows, weight):
    """What is wrong, and what is only worth a look."""
    wrong, notes = [], []
    height, width = len(rows), len(rows[0])
    seen = {(x, y): rows[y][x] for y in range(height) for x in range(width) if rows[y][x][3]}
    if (width, height) != (SIZE, SIZE):
        is_near = width == height and SMALLEST <= width < SIZE
        (notes if is_near else wrong).append(f"it is {width}x{height}: draw it on {SIZE}x{SIZE}, without enlarging a smaller one")
    if weight > LARGEST:
        wrong.append(f"it weighs {weight} bytes, and the shop takes {LARGEST}")
    if not seen:
        return [*wrong, "it is empty"], notes
    clear = Counter(pixel[3] for pixel in seen.values() if pixel[3] < 255)
    soft = sum(count for count in clear.values() if count < LEAST_SEE_THROUGH)
    if soft or len(clear) > 1:
        wrong.append(f"{sum(clear.values())} pixels are half transparent, as in a blurred edge: each one is either painted or clear")
    elif clear:
        notes.append(f"{sum(clear.values())} pixels are see-through, all alike: right only for something that is not there yet")
    colors = {pixel[:3] for pixel in seen.values()}
    if len(colors) > MOST_COLORS:
        wrong.append(f"it has {len(colors)} colours, and {MOST_COLORS} are plenty: use a few tones for each material")
    pairs = [
        max(abs(a - b) for a, b in zip(pixel[:3], seen[x + i, y + j][:3]))
        for (x, y), pixel in seen.items() for i, j in ((1, 0), (0, 1)) if (x + i, y + j) in seen
    ]
    changes = [far for far in pairs if far]
    near = sum(far < NEAR for far in changes) / max(len(changes), 1)
    if near > SOFTEST:
        wrong.append(f"{near:.0%} of its changes of colour are a gradient: go from one tone to the next in one clear step")
    if width % 2 == 0 and height % 2 == 0 and all(
        rows[y][x] == rows[y][x + 1] == rows[y + 1][x] == rows[y + 1][x + 1] for y in range(0, height, 2) for x in range(0, width, 2)
    ):
        wrong.append("each of its pixels is two pixels wide: it is a small icon enlarged. Draw it again in its real size")
    edge = [pixel for (x, y), pixel in seen.items() if any((x + i, y + j) not in seen for i, j in SIDES)]
    outlined = sum(light(pixel) < DARK for pixel in edge) / len(edge)
    if outlined < LEAST_OUTLINE:
        notes.append(f"only {outlined:.0%} of its edge is dark: without an outline it gets lost over some grounds")
    left, right = min(x for x, _ in seen), max(x for x, _ in seen)
    top, bottom = min(y for _, y in seen), max(y for _, y in seen)
    if max(right - left, bottom - top) + 1 < LEAST_FILLED * width // SIZE:
        notes.append(f"it takes {right - left + 1}x{bottom - top + 1}: it looks small beside the others. Fill {LEAST_FILLED} to {SIZE}")
    if abs(left - (width - 1 - right)) > FARTHEST or abs(top - (height - 1 - bottom)) > FARTHEST:
        notes.append(f"it is not in the middle: it leaves {left} and {width - 1 - right} at its sides, {top} above and {height - 1 - bottom} below")
    loose = [(x, y) for (x, y), pixel in seen.items() if not any(seen.get((x + i, y + j)) == pixel for i, j in AROUND)]
    if len(loose) > MOST_LOOSE:
        notes.append(f"{len(loose)} pixels are alone, with none of their colour around: they look like dust. The first ones: {loose[:5]}")
    return wrong, notes


def sheet(rows, others):
    """The icon enlarged over both grounds, and below it in its real size, the first of a line with the others."""
    zoom, gap = 9, 12
    grounds = [(232, 232, 226, 255), (33, 39, 43, 255)]
    large = SIZE * zoom + 2 * gap
    small = (SIZE + gap) * 2 + gap
    width = 2 * large
    height = large + small
    paper = [[grounds[x >= large if y < large else y >= large + small // 2] for x in range(width)] for y in range(height)]

    def put(icon, left, top, times):
        for y, row in enumerate(icon):
            for x, pixel in enumerate(row):
                if not pixel[3]:
                    continue
                for b in range(top + y * times, min(top + (y + 1) * times, height)):
                    for a in range(left + x * times, min(left + (x + 1) * times, width)):
                        paper[b][a] = tuple((part * pixel[3] + under * (255 - pixel[3])) // 255 for part, under in zip(pixel[:3], paper[b][a])) + (255,)

    times = max(1, SIZE * zoom // max(len(rows), len(rows[0])))
    put(rows, gap, gap, times)
    put(rows, large + gap, gap, times)
    for place, icon in enumerate([rows, *others]):
        for line in range(2):
            put(icon, gap + place * (SIZE + gap), large + gap // 2 + line * (small // 2), SIZE // max(len(icon), len(icon[0])) or 1)
    return paper


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    path, to = sys.argv[1:]
    rows = read_png(path)
    wrong, notes = troubles(rows, Path(path).stat().st_size)
    write_png(to, sheet(rows, [draw().rows() for draw in ICONS]))
    for text in wrong:
        print(f"WRONG  {text}")
    for text in notes:
        print(f"look   {text}")
    print(f"{to}: look at it before going on" if wrong or notes else f"{to}: nothing wrong was found. Look at it: only the eye says whether it is good")
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main()
