import unittest

from PIL import Image

from card import BACKGROUND, PICTURE, SIZE, SMALLEST, TEXT, WIDTH, TITLE, card, title, words

ICON = Image.new("RGBA", (40, 40), (0, 0, 255, 255))


class Card(unittest.TestCase):
    def test_a_long_name_gets_smaller_and_never_reaches_the_picture(self):
        self.assertLessEqual(words("The longest name of a plugin", TITLE, 6).width, WIDTH)
        self.assertLess(TEXT + WIDTH, SIZE[0] - PICTURE + 100)

    def test_a_long_name_goes_in_two_lines_and_a_short_one_in_one(self):
        self.assertEqual(len(title("Lamp")[0]), 1)
        lines, scale = title("Marketplace prices and alerts")
        self.assertEqual(len(lines), 2)
        self.assertGreaterEqual(scale, SMALLEST)
        self.assertLessEqual(max(line.width for line in lines), WIDTH)
        self.assertEqual(len(title("Averyveryverylongnamewithoutspaces")[0]), 1)

    def test_every_card_has_the_same_size_whatever_the_pictures(self):
        for pictures in ([], [(400, 663)], [(810, 90), (520, 692)], [(1140, 655)]):
            drawn = card("Lamp", "1.0.0", ["Pip"], ICON, [Image.new("RGB", size, (0, 200, 0)) for size in pictures])
            self.assertEqual(drawn.size, SIZE)
            self.assertNotEqual(drawn.getpixel((SIZE[0] - 1, SIZE[1] // 2)), BACKGROUND)


if __name__ == "__main__":
    unittest.main()
