import unittest

from announce import LETTERS, changed, form, messages


def plugin(name, version, **others):
    return {"id": name, "version": version, "name": {"en": name.title()}, "description": {"en": "Gives light"},
            "authors": ["Pip"], "icon": "icon.png", **others}


def told(before, now, cards=()):
    return messages(changed({"plugins": before}, {"plugins": now}), "abc", "7", cards)


def embeds(before, now):
    return [embed for message in told(before, now) for embed in message["embeds"]]


class Messages(unittest.TestCase):
    def test_nothing_is_said_when_nothing_changes(self):
        self.assertEqual(told([plugin("lamp", "1.0.0")], [plugin("lamp", "1.0.0")]), [])

    def test_the_first_list_of_a_client_says_nothing(self):
        self.assertEqual(told([], [plugin("lamp", "1.0.0")]), [])

    def test_a_plugin_that_was_not_there_is_new(self):
        said = embeds([plugin("lamp", "1.0.0")], [plugin("lamp", "1.0.0"), plugin("sofa", "1.0.0")])
        self.assertEqual([embed["title"] for embed in said], ["New: Sofa 1.0.0"])
        self.assertEqual(said[0]["description"], "Gives light")

    def test_an_update_says_the_news_of_every_version_since_the_one_before(self):
        news = {version: {"en": f"News of {version}"} for version in ("1.2.0", "1.9.0", "1.10.0")}
        said = embeds([plugin("lamp", "1.2.0")], [plugin("lamp", "1.10.0", news=news)])
        self.assertEqual(said[0]["title"], "Lamp 1.2.0 → 1.10.0")
        self.assertEqual(said[0]["description"], "News of 1.10.0\nNews of 1.9.0")

    def test_an_update_without_news_says_what_the_plugin_does(self):
        self.assertEqual(embeds([plugin("lamp", "1.0.0")], [plugin("lamp", "1.0.1")])[0]["description"], "Gives light")

    def test_many_changes_go_in_several_messages_and_notify_once(self):
        long = {"en": "word " * LETTERS}
        now = [plugin(f"lamp-{number}", "1.0.0", description=long) for number in range(12)]
        said = told([plugin("sofa", "1.0.0")], now)
        self.assertEqual([len(message["embeds"]) for message in said], [10, 2])
        self.assertEqual(["<@&7>" in message["content"] for message in said], [True, False])
        for message in said:
            letters = sum(len(embed["title"]) + len(embed["description"]) + len(embed["footer"]["text"]) for embed in message["embeds"])
            self.assertLessEqual(letters, 6000)

    def test_a_plugin_goes_with_its_card_and_without_one_with_its_icon(self):
        lamp, sofa = told([plugin("bed", "1.0.0")], [plugin("lamp", "1.0.0"), plugin("sofa", "1.0.0")], {"lamp": b"PNG"})[0]["embeds"]
        self.assertEqual(lamp["image"]["url"], "attachment://lamp.png")
        self.assertNotIn("image", sofa)
        self.assertTrue(sofa["thumbnail"]["url"].endswith("/abc/plugins/sofa/images/icon.png"))

    def test_the_form_has_the_cards_of_its_message_and_no_others(self):
        cards = {"lamp": b"the lamp", "sofa": b"the sofa"}
        body, kind = form(told([plugin("bed", "1.0.0")], [plugin("lamp", "1.0.0")], cards)[0], cards)
        self.assertIn(b'name="files[0]"; filename="lamp.png"', body)
        self.assertIn(b"the lamp", body)
        self.assertNotIn(b"the sofa", body)
        self.assertTrue(body.endswith(f"--{kind.split('=')[1]}--\r\n".encode()))


if __name__ == "__main__":
    unittest.main()
