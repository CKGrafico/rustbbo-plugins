import json
import unittest
from unittest.mock import patch

import downloads
from downloads import added, counted


def file(number, version, count):
    return {"version": version, "published": "2001-09-09", "downloads": count, "file": number}


def release(number, count, *others):
    plugin = {"name": "lamp.plugin", "created_at": "2001-09-09T01:46:40Z", "download_count": count, "id": number}
    return {"tag_name": "catalogue-1", "assets": [plugin, *({"name": name} for name in others)]}


class Added(unittest.TestCase):
    def test_a_new_version_adds_to_the_ones_before(self):
        lamp = added([("lamp", file(2, "1.1.0", 3)), ("lamp", file(1, "1.0.0", 40))])["lamp"]
        self.assertEqual(lamp["total"], 43)
        self.assertEqual([known["version"] for known in lamp["versions"]], ["1.0.0", "1.1.0"])

    def test_the_same_file_is_counted_once_with_its_largest_number(self):
        for counts in ([40, 40], [40, 55], [55, 0, 40]):
            files = [("lamp", file(1, "1.0.0", count)) for count in counts]
            self.assertEqual(added(files)["lamp"]["total"], max(counts))


class Counted(unittest.TestCase):
    def total(self, of, texts):
        with patch.object(downloads, "gh", lambda *arguments: json.dumps(texts[arguments[4]])):
            return added(counted([of]))["lamp"]["total"]

    def test_what_was_kept_goes_on_with_any_of_its_copies(self):
        index = {"plugins": [{"id": "lamp", "version": "1.1.0"}]}
        kept = added([("lamp", file(1, "1.0.0", 40))])
        texts = {"index.json": index, "downloads.json": kept, "downloads.backup.json": kept}
        self.assertEqual(self.total(release(2, 3, "index.json"), texts), 3)
        self.assertEqual(self.total(release(2, 3, "index.json", "downloads.json", "downloads.backup.json"), texts), 43)
        self.assertEqual(self.total(release(2, 3, "index.json", "downloads.backup.json"), texts), 43)


if __name__ == "__main__":
    unittest.main()
