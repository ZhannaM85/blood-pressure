#!/usr/bin/env python3
"""Write the Trunk dist file list and build version into dist/sw.js."""

from __future__ import annotations

import json
import pathlib
import re
import sys

SHELL_SUFFIXES = {
    ".html",
    ".js",
    ".css",
    ".wasm",
    ".bin",
    ".webmanifest",
    ".png",
    ".svg",
}
SKIP_NAMES = {"sw.js", "version.json"}


def shell_urls(dist: pathlib.Path) -> list[str]:
    urls = ["./"]
    for path in sorted(dist.rglob("*")):
        if not path.is_file():
            continue
        if path.name in SKIP_NAMES or path.name.startswith("."):
            continue
        if path.suffix.lower() not in SHELL_SUFFIXES:
            continue
        rel = path.relative_to(dist).as_posix()
        urls.append("./" + rel)
    # Keep a stable unique order with index.html near the front.
    seen: set[str] = set()
    ordered: list[str] = []
    for url in ["./index.html", *urls]:
        if url not in seen:
            seen.add(url)
            ordered.append(url)
    return ordered


def build_version(dist: pathlib.Path) -> str:
    version_path = dist / "version.json"
    if version_path.is_file():
        try:
            data = json.loads(version_path.read_text(encoding="utf-8"))
            version = str(data.get("version") or "").strip()
            if version:
                return version
        except json.JSONDecodeError:
            pass
    return "dev"


def inject(dist: pathlib.Path) -> None:
    sw_path = dist / "sw.js"
    text = sw_path.read_text(encoding="utf-8")
    version = build_version(dist)
    precache = shell_urls(dist)
    text = re.sub(
        r"/\* BP_SHELL_VERSION \*/\nvar SHELL_VERSION = \".*?\";",
        f'/* BP_SHELL_VERSION */\nvar SHELL_VERSION = "{version}";',
        text,
        count=1,
    )
    precache_js = json.dumps(precache, indent=2)
    text = re.sub(
        r"/\* BP_PRECACHE \*/\nvar PRECACHE = \[[\s\S]*?\];",
        f"/* BP_PRECACHE */\nvar PRECACHE = {precache_js};",
        text,
        count=1,
    )
    if f'var SHELL_VERSION = "{version}";' not in text:
        raise SystemExit("failed to inject SHELL_VERSION into dist/sw.js")
    if "./index.html" not in text:
        raise SystemExit("failed to inject PRECACHE into dist/sw.js")
    sw_path.write_text(text, encoding="utf-8")
    print(f"injected {len(precache)} shell files into {sw_path} (cache bp-shell-{version})")


def main() -> None:
    dist = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "dist")
    if not (dist / "sw.js").is_file():
        raise SystemExit(f"missing {dist / 'sw.js'}")
    inject(dist)


if __name__ == "__main__":
    main()
