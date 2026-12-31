"""Tells Discord which plugins are new or have a new version: `python tools/announce.py <list before> <list now>`.

The address of the webhook is in DISCORD_WEBHOOK and the role to notify in DISCORD_ROLE.
"""

import io
import json
import os
import sys
import urllib.request
import uuid
from pathlib import Path

REPOSITORY = "michyaraque/rustbbo-plugins"
PLUGINS = Path(__file__).parent.parent / "plugins"
CARD = "attachment://"
NEW = 0x57F287
UPDATED = 0x3498DB
# Discord takes up to 10 embeds and 6000 letters in a message.
EMBEDS = 10
LETTERS = 450


def number(version):
    return tuple(int(part) if part.isdigit() else 0 for part in version.split("."))


def shortened(text):
    return text if len(text) <= LETTERS else text[:LETTERS].rsplit(" ", 1)[0] + "…"


def news_since(plugin, before):
    """What the author says of every version after the one there was."""
    news = plugin.get("news") or {}
    versions = sorted((version for version in news if number(before) < number(version) <= number(plugin["version"])), key=number)
    return "\n".join(news[version]["en"] for version in reversed(versions) if news[version].get("en"))


def embed(plugin, before, commit, has_card):
    name = plugin["name"]["en"]
    folder = f"plugins/{plugin['id']}"
    if before is None:
        title, color, text = f"New: {name} {plugin['version']}", NEW, plugin["description"]["en"]
    else:
        title, color = f"{name} {before} → {plugin['version']}", UPDATED
        text = news_since(plugin, before) or plugin["description"]["en"]
    said = {
        "title": title[:100],
        "url": f"https://github.com/{REPOSITORY}/tree/main/{folder}",
        "color": color,
        "description": shortened(text),
    }
    if has_card:
        return said | {"image": {"url": f"{CARD}{plugin['id']}.png"}}
    return said | {
        "footer": {"text": f"By {', '.join(plugin['authors'])}"[:40]},
        "thumbnail": {"url": f"https://raw.githubusercontent.com/{REPOSITORY}/{commit}/{folder}/images/{plugin['icon']}"},
    }


def changed(before, now):
    """Every plugin that is new or has another version, with the version it had."""
    known = {plugin["id"]: plugin["version"] for plugin in before["plugins"]}
    # The first list for a new version of the client begins empty, and its plugins are not new.
    if not known:
        return []
    return [(plugin, known.get(plugin["id"])) for plugin in now["plugins"] if known.get(plugin["id"]) != plugin["version"]]


def messages(changes, commit, role, cards=()):
    embeds = [embed(plugin, before, commit, plugin["id"] in cards) for plugin, before in changes]
    groups = [embeds[start:start + EMBEDS] for start in range(0, len(embeds), EMBEDS)]
    return [{
        "content": "" if index else f"<@&{role}> The plugin list has changed. Install and update them from the client.",
        "allowed_mentions": {"roles": [role]},
        "embeds": group,
    } for index, group in enumerate(groups)]


def draw(changes):
    """The card of each plugin. One that cannot be drawn is told without it."""
    cards = {}
    for plugin, before in changes:
        try:
            from card import plugin_card
            file = io.BytesIO()
            plugin_card(PLUGINS / plugin["id"], plugin, before is None).save(file, "PNG", optimize=True)
            cards[plugin["id"]] = file.getvalue()
        except (ImportError, OSError, ValueError) as error:
            print(f"::warning::there is no card for {plugin['id']}: {error}")
    return cards


def form(message, cards):
    """The message and its cards in one form, as Discord takes files."""
    names = [embed["image"]["url"].removeprefix(CARD) for embed in message["embeds"] if "image" in embed]
    attachments = [{"id": number, "filename": name} for number, name in enumerate(names)]
    boundary = uuid.uuid4().hex
    parts = [('name="payload_json"', "application/json", json.dumps(message | {"attachments": attachments}).encode())]
    parts += [(f'name="files[{number}]"; filename="{name}"', "image/png", cards[name.removesuffix(".png")]) for number, name in enumerate(names)]
    body = b"".join(
        f"--{boundary}\r\nContent-Disposition: form-data; {name}\r\nContent-Type: {kind}\r\n\r\n".encode() + data + b"\r\n"
        for name, kind, data in parts
    )
    return body + f"--{boundary}--\r\n".encode(), f"multipart/form-data; boundary={boundary}"


def send(address, message, cards, method="POST"):
    body, kind = form(message, cards)
    request = urllib.request.Request(address, body, {
        "Content-Type": kind,
        "User-Agent": "plugin-list (https://github.com, 1.0)",
    }, method=method)
    with urllib.request.urlopen(request, timeout=60) as answer:
        return json.load(answer)


def main():
    before, now = (json.loads(Path(name).read_text(encoding="utf-8")) for name in sys.argv[1:3])
    webhook = os.environ.get("DISCORD_WEBHOOK")
    if not webhook:
        print("::warning::the secret DISCORD_PLUGINS_WEBHOOK is missing: Discord was not told")
        return
    changes = changed(before, now)
    cards = draw(changes)
    for message in messages(changes, os.environ["GITHUB_SHA"], os.environ["DISCORD_ROLE"], cards):
        send(f"{webhook}?wait=true", message, cards)


if __name__ == "__main__":
    main()
