"""Draws an icon with whole pixels and flat colours. It needs nothing but Python.

A shape is a set of pixels, with its outline inside. Shapes are cut and joined with `&`, `|` and `-`.
"""

import colorsys
import struct
import zlib

INK = "#17121c"


class Shape(frozenset):
    """Some pixels. The light comes from the upper left."""

    def __and__(self, other):
        return Shape(frozenset.__and__(self, other))

    def __or__(self, other):
        return Shape(frozenset.__or__(self, other))

    def __sub__(self, other):
        return Shape(frozenset.__sub__(self, other))

    def _facing(self, *sides):
        return Shape(p for p in self if any((p[0] + x, p[1] + y) not in self for x, y in sides))

    def border(self):
        return self._facing((1, 0), (-1, 0), (0, 1), (0, -1))

    def inside(self, steps=1):
        """What is left without its outline."""
        shape = self
        for _ in range(steps):
            shape = shape - shape.border()
        return shape

    def lit(self, steps=1):
        """The pixels of its edge that look at the light."""
        return self - self.moved(steps, steps)

    def dim(self, steps=1):
        """The pixels of its edge that look away from the light."""
        return self - self.moved(-steps, -steps)

    def moved(self, x, y):
        return Shape((a + x, b + y) for a, b in self)

    def mirrored(self, size=40):
        return Shape((size - 1 - a, b) for a, b in self)


def rect(x, y, width, height, cut=0):
    """`cut` takes off so many steps of each corner."""
    right, bottom = x + width - 1, y + height - 1
    return Shape(
        (a, b)
        for a in range(x, right + 1)
        for b in range(y, bottom + 1)
        if min(a - x, right - a) + min(b - y, bottom - b) >= cut
    )


def line(*points):
    pixels = set()
    for (x, y), (to_x, to_y) in zip(points, points[1:]):
        steps = max(abs(to_x - x), abs(to_y - y), 1)
        for step in range(steps + 1):
            pixels.add((x + (2 * (to_x - x) * step + steps) // (2 * steps), y + (2 * (to_y - y) * step + steps) // (2 * steps)))
    return Shape(pixels)


def polygon(*points):
    """With slopes of 1:1, 2:1 or 1:2 its steps are all alike."""
    pixels = set(line(*points, points[0]))
    for y in range(min(b for _, b in points), max(b for _, b in points) + 1):
        crossed = sorted(
            a + (y + 0.5 - b) * (c - a) / (d - b)
            for (a, b), (c, d) in zip(points, points[1:] + points[:1])
            if (b <= y + 0.5) != (d <= y + 0.5)
        )
        for start, end in zip(crossed[::2], crossed[1::2]):
            pixels.update((x, y) for x in range(int(start + 0.999), int(end) + 1))
    return Shape(pixels)


def ellipse(x, y, width, height):
    a, b = width / 2, height / 2
    return Shape(
        (x + i, y + j)
        for i in range(width)
        for j in range(height)
        if ((i + 0.5 - a) / a) ** 2 + ((j + 0.5 - b) / b) ** 2 <= 1
    )


def rgb(color):
    return tuple(int(color[at:at + 2], 16) for at in (1, 3, 5))


def alpha(color):
    return int(color[7:9] or "ff", 16)


def ramp(color, steps=4):
    """Flat tones of a material, from the darkest to the lightest: `deep, dark, base, light = ramp("#d94a5c")`.

    The shadows go towards blue and the lights towards yellow, as in good pixel art. `base` is the given colour.
    """
    hue, value, saturation = colorsys.rgb_to_hls(*(part / 255 for part in rgb(color)))
    tones = []
    for step in range(steps):
        far = step - (steps - 2)
        goal = 0.7 if far < 0 else 0.15
        turn = ((goal - hue + 0.5) % 1 - 0.5) * 0.09 * abs(far)
        tone = value * (1 + 0.27 * far) if far < 0 else value + (1 - value) * 0.42 * far
        tones.append("#%02x%02x%02x" % tuple(round(255 * part) for part in colorsys.hls_to_rgb((hue + turn) % 1, tone, saturation)))
    return tones


class Icon:
    def __init__(self, size=40):
        self.size = size
        self.pixels = {}

    def paint(self, shape, color):
        """Paints it with one colour, or takes those pixels away with None. `#4fa05a90` is see-through."""
        for x, y in shape:
            if color is None:
                self.pixels.pop((x, y), None)
            elif 0 <= x < self.size and 0 <= y < self.size:
                self.pixels[x, y] = color

    def solid(self, shape, tones, ink=INK, edge=1):
        """A thing with volume: its outline, its colour, a light edge and a dark one. It gives back what is inside of the outline."""
        *_, dark, base, light = tones
        inside = shape.inside()
        self.paint(shape, ink)
        self.paint(inside, base)
        self.paint(inside.lit(edge), light)
        self.paint(inside.dim(edge), dark)
        return inside

    def block(self, shape, tones, depth=(2, 2), edge=1):
        """The same with thickness: its side goes from the face to `depth`, such as (3, 3), (-3, 2) or (0, 5)."""
        deep, dark, *_ = tones
        across, down = depth
        steps = max(abs(across), abs(down), 1)
        whole = shape
        for step in range(1, steps + 1):
            whole |= shape.moved(round(across * step / steps), round(down * step / steps))
        self.paint(whole, INK)
        self.paint(whole.inside(), deep if across > 0 else dark)
        inside = self.solid(shape, tones, deep, edge)
        self.paint(whole.border(), INK)
        return inside

    def weave(self, shape, color):
        """A texture of two tones in order, for cloth, a grip or a grating: one pixel out of two, in a chequer."""
        self.paint((p for p in shape if (p[0] + p[1]) % 2), color)

    def stamp(self, x, y, rows, colors):
        """Pixels drawn by hand, a letter for each colour and a dot for nothing."""
        for down, row in enumerate(rows.split()):
            for along, letter in enumerate(row):
                if letter != ".":
                    self.paint({(x + along, y + down)}, colors[letter])

    def rows(self):
        clear = (0, 0, 0, 0)
        return [[(*rgb(self.pixels[x, y]), alpha(self.pixels[x, y])) if (x, y) in self.pixels else clear for x in range(self.size)] for y in range(self.size)]

    def save(self, path):
        write_png(path, self.rows())


def write_png(path, rows):
    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    body = b"".join(b"\0" + bytes(part for pixel in row for part in pixel) for row in rows)
    head = struct.pack(">IIBBBBB", len(rows[0]), len(rows), 8, 6, 0, 0, 0)
    with open(path, "wb") as file:
        file.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(body, 9)) + chunk(b"IEND", b""))
