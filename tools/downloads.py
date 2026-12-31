"""Says how many times each plugin has been downloaded: `python tools/downloads.py`.

GitHub counts the downloads of a file and forgets them when the next version takes its place. The ones of every file there has
been are kept in downloads.json, in the release. `--save <file>` writes the next one, and publishing uploads it before it
changes any plugin.
"""

import json
import subprocess
import sys
from pathlib import Path

# Two copies, because GitHub deletes a file before it takes the new one: when that fails, the other is still there.
COPIES = ("downloads.json", "downloads.backup.json")
LIST = "index.json"
LISTS = "catalogue-"
EXTENSION = ".plugin"


def gh(*arguments):
    return subprocess.run(["gh", *arguments], check=True, capture_output=True, encoding="utf-8").stdout


def read(release, name):
    """A file of a release, or nothing when it is not there."""
    if all(asset["name"] != name for asset in release["assets"]):
        return None
    return json.loads(gh("release", "download", release["tag_name"], "--pattern", name, "--output", "-"))


def counted(releases):
    """Every file that was kept, and every one that can be downloaded now."""
    files = []
    for release in releases:
        for copy in COPIES:
            for name, plugin in (read(release, copy) or {}).items():
                files += [(name, known) for known in plugin["versions"]]
        versions = {plugin["id"]: plugin["version"] for plugin in (read(release, LIST) or {"plugins": []})["plugins"]}
        for asset in release["assets"]:
            if asset["name"].endswith(EXTENSION):
                name = asset["name"].removesuffix(EXTENSION)
                files.append((name, {
                    "version": versions.get(name),
                    "published": asset["created_at"][:10],
                    "downloads": asset["download_count"],
                    "file": asset["id"],
                }))
    return files


def added(files):
    """The total of each plugin. A file that comes several times is counted once, with its largest number."""
    plugins = {}
    for name, now in files:
        known = plugins.setdefault(name, {}).setdefault(now["file"], dict(now))
        known["downloads"] = max(known["downloads"], now["downloads"])
    return {
        name: {
            "total": sum(known["downloads"] for known in versions.values()),
            "versions": sorted(versions.values(), key=lambda known: known["file"]),
        }
        for name, versions in sorted(plugins.items())
    }


def main():
    releases = json.loads(gh("api", "repos/{owner}/{repo}/releases?per_page=100"))
    plugins = added(counted([release for release in releases if release["tag_name"].startswith(LISTS)]))
    if sys.argv[1:2] == ["--save"]:
        Path(sys.argv[2]).write_text(json.dumps(plugins, indent=2) + "\n", encoding="utf-8", newline="\n")
    for name, plugin in sorted(plugins.items(), key=lambda one: -one[1]["total"]):
        versions = ", ".join(f"{known['version']}: {known['downloads']}" for known in plugin["versions"])
        print(f"{plugin['total']:7} {name} ({versions})")


if __name__ == "__main__":
    main()
