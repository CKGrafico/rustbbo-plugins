"""Five icons drawn with `pixels.py`. `python references/examples.py <folder>` writes them, to see each one beside its code."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))

from pixels import INK, Icon, ellipse, line, polygon, ramp, rect


def price_tag():
    """A shape with slopes of 1:1, and a second thing in front that says what it is about."""
    icon = Icon()
    red, gold = ramp("#d5455a"), ramp("#f5b731")
    tag = polygon((21, 2), (34, 2), (37, 5), (37, 18), (19, 36), (16, 36), (2, 22), (2, 21))
    inside = icon.solid(tag, red, edge=2)
    seam = inside.inside(3)
    icon.paint(seam.border() & {(x, y) for x, y in seam if (x - y) % 4 < 2 and x < 24}, red[3])
    hole = ellipse(28, 5, 7, 7)
    icon.paint(hole, INK)
    icon.paint(hole.inside(), None)
    coin = ellipse(18, 18, 21, 21)
    inside = icon.solid(coin, gold)
    icon.paint(inside.inside(2), gold[1])
    icon.paint(inside.inside(3), gold[2])
    icon.stamp(25, 24, ".kkkk. kkkkkk kk..kk kk.... kk.... kk..kk kkkkkk .kkkk.", {"k": gold[0]})
    return icon


def message_log():
    """Three materials, each with its own tones. The notebook is leaning and has thickness, and the bubble comes out of it."""
    icon = Icon()
    teal, paper, blue = ramp("#2f8f9d"), ramp("#ece5d2"), ramp("#4a8fe0")
    cover = polygon((4, 8), (25, 1), (31, 25), (10, 32))
    icon.block(cover, teal, depth=(3, 3))
    page = polygon((8, 9), (23, 4), (28, 24), (13, 29))
    icon.paint(page, teal[0])
    icon.paint(page.inside(), paper[2])
    icon.paint(page.inside().dim(), paper[1])
    for at in range(4):
        icon.paint(line((11 + at, 12 + 4 * at), (20 + at, 9 + 4 * at)), "#d5455a" if at == 1 else "#98a5ad")
    for at in range(4):
        icon.stamp(2 + at + at // 2, 11 + 6 * at, "kkkkk ksssk kkkkk", {"k": INK, "s": "#cfd8de"})
    bubble = rect(17, 18, 20, 13, cut=2) | polygon((22, 28), (22, 36), (29, 28))
    icon.block(bubble, blue, depth=(2, 2))
    for x in (21, 26, 31):
        icon.paint(rect(x, 23, 3, 3), "#ffffff")
    return icon


def quick_button():
    """The side of the button gives it its height, and the bolt is stuck in it: it is over the edge, with its shadow in the well."""
    icon = Icon()
    grey, yellow = ramp("#5d6378"), ramp("#ffc42e")
    icon.block(rect(1, 11, 38, 21, cut=3), grey, depth=(0, 7))
    well = rect(5, 15, 30, 13, cut=2)
    icon.paint(well, grey[1])
    icon.paint(well.lit(), grey[0])
    bolt = polygon((22, 1), (10, 17), (17, 17), (13, 29), (28, 12), (21, 12), (27, 1))
    icon.paint(bolt.moved(3, 2) & well, grey[0])
    icon.block(bolt, yellow, depth=(2, 1))
    return icon


def crate():
    """In perspective, as an isometric game: slopes of 2:1 and one tone for each face, the top the lightest and the right the darkest."""
    icon = Icon()
    wood, steel = ramp("#c98a45"), ramp("#6d7690")
    top = polygon((20, 1), (38, 10), (20, 19), (19, 19), (1, 10), (19, 1))
    left = polygon((1, 10), (19, 19), (19, 38), (1, 29))
    right = polygon((38, 10), (20, 19), (20, 38), (38, 29))
    for face, tone in ((left, wood[2]), (right, wood[1]), (top, wood[3])):
        icon.paint(face, tone)
    for down in (6, 13):
        icon.paint(line((1, 10 + down), (19, 19 + down)), wood[1])
        icon.paint(line((38, 10 + down), (20, 19 + down)), wood[0])
    for along in (6, 12):
        icon.paint(line((1 + along, 10 + along // 2), (19 + along, 1 + along // 2)), wood[2])
    icon.paint(line((1, 10), (19, 19)) | line((38, 10), (20, 19)), wood[3])
    band = rect(8, 0, 5, 40)
    icon.paint(band & left, steel[2])
    icon.paint(rect(8, 0, 1, 40) & left, steel[3])
    icon.paint(band.mirrored() & right, steel[1])
    whole = top | left | right
    icon.paint(rect(19, 20, 2, 18), wood[0])
    icon.paint(whole.border(), INK)
    return icon


def bell():
    """A round thing made of several shapes that share one outline. Its light is an edge, never a white shine."""
    icon = Icon()
    gold, red = ramp("#f2ad2b"), ramp("#df4450")
    icon.solid(ellipse(15, 29, 10, 9), gold)
    icon.solid(rect(17, 1, 6, 7, cut=1), gold)
    dome = ellipse(8, 4, 24, 26) - rect(0, 26, 40, 14) | rect(8, 17, 24, 9) | polygon((8, 24), (31, 24), (35, 31), (4, 31))
    inside = icon.solid(dome, gold, edge=2)
    icon.paint(inside & rect(0, 25, 40, 1), gold[1])
    icon.solid(rect(2, 28, 36, 6, cut=1), gold)
    icon.solid(ellipse(23, 1, 16, 16), red)
    icon.stamp(29, 4, "wwww wwww wwww .ww. .ww. .... .ww. .ww.", {"w": "#ffffff"})
    return icon


ICONS = (price_tag, message_log, quick_button, crate, bell)

if __name__ == "__main__":
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    for draw in ICONS:
        draw().save(folder / f"{draw.__name__}.png")
