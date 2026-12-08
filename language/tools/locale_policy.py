"""Host reference policy; not a language detector or full BCP 47 validator."""
import json
import math
import re
from pathlib import Path

KEYS = frozenset(("ui.settings", "ui.ready", "ui.pause", "ui.language"))
TAG = re.compile(r"[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*\Z")
PACK_DIR = Path(__file__).resolve().parents[1] / "packs"


def tag_key(tag):
    if not isinstance(tag, str) or len(tag) > 128 or not TAG.fullmatch(tag):
        raise ValueError("unsupported tag syntax")
    return tag.lower()


def load_packs(directory=PACK_DIR):
    result = {}
    for path in sorted(Path(directory).glob("*.json")):
        pack = json.loads(path.read_text(encoding="utf-8"))
        key = tag_key(pack["tag"])
        if key in result or path.stem != pack["tag"]:
            raise ValueError("duplicate or inconsistent pack")
        if (set(pack) != {"schema_version", "tag", "direction", "status", "messages"}
                or type(pack["schema_version"]) is not int or pack["schema_version"] != 1
                or pack["direction"] not in ("ltr", "rtl")
                or pack["status"] not in ("draft", "reviewed", "tested")
                or not isinstance(pack["messages"], dict)
                or set(pack["messages"]) != KEYS
                or any(not isinstance(v, str) or not v.strip() or len(v) > 256
                       for v in pack["messages"].values())):
            raise ValueError("invalid pack")
        result[key] = pack
    if "en" not in result:
        raise ValueError("default pack missing")
    return result


def lookup(requested, packs, default="en"):
    """Exact/parent matching, no implicit likely-script inference."""
    key = tag_key(requested)
    while key:
        if key in packs:
            return packs[key]["tag"]
        key = key.rpartition("-")[0]
        if key and len(key.rsplit("-", 1)[-1]) == 1:
            key = key.rpartition("-")[0]
    return packs[tag_key(default)]["tag"]


class Preference:
    """Conversation policy only; UI uses an independent preference."""
    def __init__(self, current="en", auto=False):
        self.current = tag_key(current)
        self.auto = auto
        self.manual = None
        self.pending = None
        self.count = 0

    def pin(self, tag):
        self.manual = self.current = tag_key(tag)
        self.pending = None
        self.count = 0

    def observe(self, tag, confidence, runner_up):
        candidate = tag_key(tag)
        if not all(isinstance(v, (int, float)) and math.isfinite(v) and 0 <= v <= 1
                   for v in (confidence, runner_up)):
            raise ValueError("invalid confidence")
        if self.manual is not None or not self.auto:
            return self.current
        if confidence < .85 or confidence - runner_up < .15 or candidate == self.current:
            self.pending, self.count = None, 0
            return self.current
        if candidate == self.pending:
            self.count += 1
        else:
            self.pending, self.count = candidate, 1
        if self.count >= 2:
            self.current = candidate
            self.pending, self.count = None, 0
        return self.current

    def unpin(self):
        self.manual = None
        self.pending, self.count = None, 0
