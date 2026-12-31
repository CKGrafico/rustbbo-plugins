"""Tells Discord which plugins are new or have a new version: `python tools/announce.py <list before> <list now>`.

The address of the webhook is in DISCORD_WEBHOOK and the role to notify in DISCORD_ROLE.
"""

import json
import os
import sys
import urllib.request
from pathlib import Path

REPOSITORY = "michyaraque/rustbbo-plugins"
NEW = 0x57F287
UPDATED = 0x3498DB
# Discord takes up to 10 embeds and 6000 letters in a message.
EMBEDS = 10
LETTERS = 450


def number(version):
    return tuple(int(part) if part.isdigit() else 0 for part in version.split("."))


def shortened(text):
    return text if len(text) <= LETTERS else text[:LETTERS].rsplit(" ", 1)[0] + "…"


def changes(plugin, before):
    """What the author says of every version after the one there was."""
    news = plugin.get("news") or {}
    versions = sorted((version for version in news if number(before) < number(version) <= number(plugin["version"])), key=number)
    return "\n".join(news[version]["en"] for version in reversed(versions) if news[version].get("en"))


def embed(plugin, before, commit):
    name = plugin["name"]["en"]
    folder = f"plugins/{plugin['id']}"
    if before is None:
        title, color, text = f"New: {name} {plugin['version']}", NEW, plugin["description"]["en"]
    else:
        title, color = f"{name} {before} → {plugin['version']}", UPDATED
        text = changes(plugin, before) or plugin["description"]["en"]
    return {
        "title": title[:100],
        "url": f"https://github.com/{REPOSITORY}/tree/main/{folder}",
        "color": color,
        "description": shortened(text),
        "footer": {"text": f"By {', '.join(plugin['authors'])}"[:40]},
        "thumbnail": {"url": f"https://raw.githubusercontent.com/{REPOSITORY}/{commit}/{folder}/images/{plugin['icon']}"},
    }


def messages(before, now, commit, role):
    known = {plugin["id"]: plugin["version"] for plugin in before["plugins"]}
    # The first list for a new version of the client begins empty, and its plugins are not new.
    if not known:
        return []
    embeds = [embed(plugin, known.get(plugin["id"]), commit) for plugin in now["plugins"] if known.get(plugin["id"]) != plugin["version"]]
    groups = [embeds[start:start + EMBEDS] for start in range(0, len(embeds), EMBEDS)]
    return [{
        "content": "" if index else f"<@&{role}> The plugin list has changed. Install and update them from the client.",
        "allowed_mentions": {"roles": [role]},
        "embeds": group,
    } for index, group in enumerate(groups)]


def send(webhook, message):
    request = urllib.request.Request(f"{webhook}?wait=true", json.dumps(message).encode(), {
        "Content-Type": "application/json",
        "User-Agent": "plugin-list (https://github.com, 1.0)",
    })
    urllib.request.urlopen(request, timeout=30).close()


def main():
    before, now = (json.loads(Path(name).read_text(encoding="utf-8")) for name in sys.argv[1:3])
    webhook = os.environ.get("DISCORD_WEBHOOK")
    if not webhook:
        print("::warning::the secret DISCORD_PLUGINS_WEBHOOK is missing: Discord was not told")
        return
    for message in messages(before, now, os.environ["GITHUB_SHA"], os.environ["DISCORD_ROLE"]):
        send(webhook, message)


if __name__ == "__main__":
    main()
