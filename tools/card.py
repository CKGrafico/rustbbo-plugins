"""Draws the card of a plugin, the picture of its message in Discord. It needs Pillow."""

import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

FONTS = Path(__file__).parent / "card"
SIZE = (1200, 400)
# Everything but the picture is drawn small and made bigger by whole numbers, so that its pixels stay sharp.
PIXEL = 4
BACKGROUND = (21, 17, 15)
GRID = (36, 31, 28)
CREAM = (246, 228, 208)
SHADOW = (143, 52, 24)
PATTERN = (52, 33, 26)
MUTED = (176, 152, 130)
NEW = (87, 242, 135)
RUST = (228, 73, 51)
ICON = 160
LEFT = 48
TEXT = LEFT + ICON + 44
PICTURE = 520
SLOPE = 100
EDGE = 8
GAP = 28
WIDTH = SIZE[0] - PICTURE - TEXT + 20
# The sizes at which a pixel of each font is a whole one.
TITLE = ("Jersey10.ttf", 1400 / 75)
SMALL = ("Silkscreen.ttf", 8)
# How much bigger the pixels of the name are at the most, and at the least before it goes in two lines.
LARGEST = 6
SMALLEST = 4


def grid():
    small = Image.new("RGB", (SIZE[0] // PIXEL, SIZE[1] // PIXEL), BACKGROUND)
    for y in range(small.height):
        for x in range(small.width):
            if (x + 2 * y) % 48 < 2 or (x - 2 * y) % 48 < 2:
                small.putpixel((x, y), GRID)
    return small.resize(SIZE, Image.Resampling.NEAREST)


def small(text, font):
    """A mask of the text in which each pixel of the font is one."""
    face = ImageFont.truetype(FONTS / font[0], font[1])
    left, top, right, bottom = face.getbbox(text)
    mask = Image.new("1", (int(right - left) + 4, int(bottom - top) + 4))
    draw = ImageDraw.Draw(mask)
    draw.fontmode = "1"
    draw.text((1 - int(left), 1 - int(top)), text, font=face, fill=1)
    return mask.crop(mask.getbbox())


def fitting(masks, most):
    """The same masks made bigger, all of them as much as the widest one lets."""
    scale = max(1, min(most, WIDTH // max(mask.width for mask in masks)))
    return [bigger(mask, scale) for mask in masks], scale


def words(text, font, scale):
    """A mask of the text with its pixels made bigger, as much as asked if it fits."""
    return fitting([small(text, font)], scale)[0][0]


def title(name):
    """The name in one line, or in two when it would be too small in one, and how much bigger its pixels are."""
    lines, scale = fitting([small(name, TITLE)], LARGEST)
    parts = name.split()
    if scale >= SMALLEST or len(parts) < 2:
        return lines, scale
    halves = [(" ".join(parts[:at]), " ".join(parts[at:])) for at in range(1, len(parts))]
    masks = [[small(half, TITLE) for half in pair] for pair in halves]
    return fitting(min(masks, key=lambda pair: max(mask.width for mask in pair)), LARGEST - 1)


def bigger(image, scale):
    return image.resize((image.width * scale, image.height * scale), Image.Resampling.NEAREST)


def side(pictures, icon):
    """What the right of the card shows: a picture that fills it, or the icon many times when there is none."""
    layer = Image.new("RGB", (PICTURE, SIZE[1]), PATTERN)
    if pictures:
        picture = next((picture for picture in pictures if picture.width >= PICTURE and picture.height >= SIZE[1]), pictures[0]).convert("RGB")
        picture = bigger(picture, max(1, math.ceil(PICTURE / picture.width), math.ceil(SIZE[1] / picture.height)))
        spare = picture.height - SIZE[1]
        layer.paste(picture, ((PICTURE - picture.width) // 2, -spare // 2 if spare < 200 else 0))
        return layer
    icon = bigger(icon, max(1, 80 // max(icon.size)))
    faint = icon.getchannel("A").point(lambda alpha: alpha * 2 // 5)
    for row in range(4):
        for column in range(-1, 5):
            layer.paste(icon, (column * 128 + row % 2 * 64, row * 108 - 4), faint)
    return layer


def slanted(start):
    """A mask of everything on the right of a slanted line made of pixels."""
    small = Image.new("L", (PICTURE // PIXEL, SIZE[1] // PIXEL))
    draw = ImageDraw.Draw(small)
    for y in range(small.height):
        draw.line((start // PIXEL + (small.height - y) * SLOPE // SIZE[1], y, small.width, y), fill=255)
    return bigger(small, PIXEL)


def card(name, version, authors, icon, pictures=(), is_new=False):
    image = grid()
    icon = icon.convert("RGBA")
    corner = (SIZE[0] - PICTURE, 0)
    image.paste(RUST, corner, slanted(0))
    image.paste(side(pictures, icon), corner, slanted(EDGE))
    icon = bigger(icon, max(1, ICON // max(icon.size)))
    image.paste(icon, (LEFT + (ICON - icon.width) // 2, (SIZE[1] - icon.height) // 2), icon)
    names, scale = title(name)
    lines = [
        (words(f"New · {version}" if is_new else f"Version {version}", SMALL, PIXEL), NEW if is_new else RUST, GAP),
        *((mask, CREAM, 2 * scale) for mask in names[:-1]),
        (names[-1], CREAM, GAP),
        (words(f"By {', '.join(authors)}", SMALL, PIXEL), MUTED, 0),
    ]
    y = (SIZE[1] - sum(mask.height + gap for mask, _, gap in lines)) // 2
    for mask, color, gap in lines:
        if color == CREAM:
            image.paste(SHADOW, (TEXT + scale, y + scale), mask)
        image.paste(color, (TEXT, y), mask)
        y += mask.height + gap
    ImageDraw.Draw(image).rectangle((0, SIZE[1] - 8, SIZE[0], SIZE[1]), fill=RUST)
    return image


def plugin_card(folder, plugin, is_new=False):
    pictures = [Image.open(path) for path in sorted((folder / "pictures").glob("*"))]
    icon = Image.open(folder / "images" / plugin["icon"])
    return card(plugin["name"]["en"], plugin["version"], plugin["authors"], icon, pictures, is_new)
