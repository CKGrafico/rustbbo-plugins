---
name: plugin-icon
description: Draws the icon of a plugin as pixel art of high quality, 40 by 40, with whole pixels, a dark outline and flat tones, and checks it. Use it whenever a plugin needs an icon.png or a better one, when creating or publishing a plugin that still has the icon of the template, when somebody says that an icon is ugly, blurred, flat or looks made by an AI, and for the pictures of its toolbar, tabs or buttons, even if they only ask for "the plugin" and nobody mentions the icon.
---

# The icon of a plugin

The icon is seen at 40 by 40 pixels, in a list with many others and in a bar. A good one is a **thing**, recognised at once, drawn
pixel by pixel. You cannot do that blind, so this skill has two tools: `pixels.py` paints whole pixels in flat colours, and `look.py`
shows the result beside the examples and says what is wrong. They only need Python.
Below, `<skill>` is the folder of this file.

## Steps

1. **Look at the examples.** Read [`references/examples.py`](references/examples.py), five icons with their code, and write them to
   see them: `python <skill>/references/examples.py <folder>`. They are the level to reach, not pictures to copy.
2. **Choose the thing.** Read what the plugin does and find the object that a player would name to explain it. Think of three and
   keep the one with the clearest silhouette. See [Choosing the thing](#choosing-the-thing).
3. **Draw it** with a script in a folder that is not committed, such as `target`. Begin with the large shapes and look at
   them before any detail: a bad silhouette is not saved by details.
4. **Look at it.** Run `look.py` and open the picture it writes. Do it after each change, not only at the end.

   ```
   python <skill>/scripts/look.py images/icon.png target/look.png
   ```

5. **Correct it** until nothing is `WRONG` and the answers to [the questions](#before-you-finish) are all yes. Three to six rounds
   are normal. The tool finds gradients and blurred edges, but not ugliness: that is up to you, with the picture in front.
6. **Show it to the person** enlarged and in its real size, and say what it is.

## Choosing the thing

- One thing, or one with a smaller one that says what is done with it. With three, none is seen.
- When there are two, **they do something together**: one is inside of the other, or lies on it, or crosses it, as the bolt that is stuck
  in the button. One beside the other is a list, and not a drawing.
- A real object, with material and volume. A symbol alone (a bolt, a star, an arrow) says little: give it something to be on, or
  make it come out of it.
- Something of this plugin. If the icon would do for ten others, look for another.
- Another one than those it will be seen with. Two bells beside each other are confused.
- Words are not read at this size. One or two large letters are, when they are the name.

## How it is drawn

| | |
|---|---|
| Size | 40 by 40, drawn at that size. The thing takes 34 to 40 pixels of its longest side, in the middle |
| Ground | clear. No tile, circle or square behind it, which makes it look like the application of a telephone |
| Outline | one pixel, almost black, all around, and also between two things when one is in front of the other. The lines inside of a thing are not black: they are the darkest tone of its material |
| Body | it has thickness: its side is seen, or it leans, or it is in perspective. Seen from the front and flat it looks like a sticker |
| Light | from the upper left, the same for everything: a light edge there, and a dark one at the lower right |
| Tones | three or four for each material, flat, with a clear step between them. `ramp` gives them |
| Colours | two or three materials, up to 32 colours in all. The most vivid is for what matters most |
| Lines | slopes of 1:1, 2:1 or 1:2, whose steps are all alike |
| Detail | the one that tells what it is: the rings of a notebook, the boards of a crate, the edge of a coin. In twos and threes of pixels |
| Texture | when the material has one, such as a grip or cloth: two near tones in a chequer, in one part only |

What makes an icon look cheap, and why:

- **Gradients and shine.** A white oval over a button, a glow around, colours that change little by little. At 40 pixels they are
  dirt. The volume comes from faces and edges, each with its flat tone.
- **Half transparent pixels.** They come from making a larger picture smaller, from fonts, and from drawing tools that smooth
  edges. What shows it enlarges with whole pixels, so the blur is enlarged too.
- **A small icon enlarged.** It has a quarter of the detail and its pixels are larger than those of its neighbours.
- **A flat silhouette.** One colour with an outline is a sketch. Give it a side, a light and a dark edge, and something on it.
- **Loose pixels** here and there, meant as texture. They look like dust.

A picture made by an image generator is not an icon, also when it says that it is pixel art: its pixels are not whole and have
hundreds of colours. Use it, if there is one, to choose the thing, and draw it here. Do not copy the
pictures of others: an icon has to be of its author, or of somebody who lets it be shared.

## Drawing

```python
import sys

sys.path.insert(0, "<skill>/scripts")

from pixels import INK, Icon, ellipse, line, polygon, ramp, rect

icon = Icon()
green = ramp("#4fa05a")
body = icon.solid(rect(3, 6, 34, 28, cut=2), green)
icon.paint(body.inside(4), green[1])
icon.save("images/icon.png")
```

A shape is a set of pixels: `a | b` joins two, `a - b` cuts one out of another, and `a & b` leaves what they share. What is painted
later goes over what was there.

| | |
|---|---|
| `rect(x, y, width, height, cut=2)` | with its corners cut in steps |
| `polygon((x, y), …)`, `ellipse(x, y, width, height)`, `line((x, y), …)` | the others |
| `ramp("#4fa05a")` | its four tones: `deep, dark, base, light`. The shadows go towards blue and the lights towards yellow |
| `icon.solid(shape, tones, edge=1)` | a thing with volume: outline, base, light edge and dark edge. It gives back its inside. `edge=2` for a large one |
| `icon.block(shape, tones, depth=(3, 3))` | the same with its side seen: `(3, 3)` to the lower right, `(0, 6)` below, as a key or a button. It is what gives most for least |
| `icon.weave(shape, color)` | a texture of two tones, over what is painted |
| `icon.paint(shape, color)` | one flat colour. `None` makes a hole |
| `icon.stamp(x, y, "ww. .ww", {"w": "#ffffff"})` | pixels by hand, a word for each row and a dot for nothing: letters, faces, small signs |
| `shape.inside(2)`, `.border()` | without its outer pixels, or only them |
| `shape.lit()`, `.dim()` | its edges to the light and away from it, for a face that `solid` does not paint |
| `shape.moved(x, y)`, `.mirrored()` | the same somewhere else, or on the other side |

- **Join before painting.** What is a single thing is one shape, such as the bubble and its tail. Painted apart, each one has its
  outline and the join is seen.
- **A second thing in front** is painted last with `solid` or `block`: its own outline separates it from what is behind. A shadow of
  one flat tone under it, `icon.paint(shape.moved(3, 2) & behind, tones[0])`, joins them.
- **Something that leans** keeps its two slopes in all of its lines: with sides of 1:4, its top, its page and its writing are of 3:1
  or 4:1 too.
- **In perspective**: slopes of 2:1, and one tone for each face, the top the lightest and the right the darkest.
  `crate` in the examples does it.
- **A circle inside of another** is a smaller `ellipse` with the same middle. `inside` with more than two steps makes it square.
- **Something that is not there yet**, such as a preview or a copy, can be see-through: one flat colour with its transparency, as
  `"#d8e8ec90"`, and an outline of dashes. It is the only good use of half transparent pixels.
- **Something sunk**, such as a screen or a slot, is the other way round: dark where the light comes from.

## Before you finish

Open the picture of `look.py` and answer with it in front:

- In the small ones of the bottom, is it known what it is without being told?
- Is it as large, as dark in its outline and as detailed as those beside it? Does it have as much body?
- Is it seen well over the light ground and over the dark one?
- Does all of it have the same light?
- Is there a pixel you cannot explain? Take it out.

Save it where the plugin keeps its images, and see that its manifest names it.

An icon of 16 or 20 pixels, such as those of a menu, a tab or a button inside of the plugin, is drawn the same way with
`Icon(16)`: only the silhouette, the outline and two or three tones fit. `look.py` asks for 40 by 40 also then; everything else it
says is still right.
