import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from locale_policy import Preference, load_packs, lookup, tag_key


class LocaleTests(unittest.TestCase):
    def setUp(self):
        self.packs = load_packs()

    def test_packs(self):
        self.assertGreaterEqual(len(self.packs), 20)
        self.assertEqual(self.packs["ar"]["direction"], "rtl")
        self.assertEqual(self.packs["vi"]["messages"]["ui.settings"], "Cài đặt")

    def test_lookup(self):
        self.assertEqual(lookup("VI-vn", self.packs), "vi")
        self.assertEqual(lookup("zh-Hant-TW", self.packs), "zh-Hant")
        self.assertEqual(lookup("zh-Hans-CN", self.packs), "zh-Hans")
        self.assertEqual(lookup("zh", self.packs), "en")
        self.assertEqual(lookup("zu-ZA", self.packs), "en")
        self.assertEqual(lookup("en-US-u-ca-gregory", self.packs), "en")

    def test_invalid(self):
        for tag in ("../en", "", "en_US", "en--US"):
            with self.assertRaises(ValueError):
                tag_key(tag)

    def test_auto_stability(self):
        p = Preference(auto=True)
        self.assertEqual(p.observe("ja", .95, .05), "en")
        self.assertEqual(p.observe("ja", .60, .40), "en")
        self.assertEqual(p.observe("ja", .95, .05), "en")
        self.assertEqual(p.observe("ja", .95, .05), "ja")

    def test_manual(self):
        p = Preference(auto=True)
        p.pin("vi")
        for _ in range(4):
            self.assertEqual(p.observe("ar", .99, .01), "vi")
        p.unpin()
        self.assertEqual(p.observe("ar", .99, .01), "vi")
        self.assertEqual(p.observe("ar", .99, .01), "ar")

    def test_opt_out(self):
        p = Preference()
        for _ in range(3):
            self.assertEqual(p.observe("ar", .99, .01), "en")

    def test_invalid_confidence(self):
        with self.assertRaises(ValueError):
            Preference(auto=True).observe("vi", float("nan"), .1)
