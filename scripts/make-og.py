#!/usr/bin/env python3
"""**配布ページの札（og.png）を、日英それぞれ撮る。**

    python3 scripts/make-og.py

文は site/identity.json（名乗りの正本）から入れる。絵の形は scripts/og/card.html。
Chrome（macOS の /Applications）を画面なしで立ち上げて 1200×630 で撮る。
撮ったら、絵を開いて字が切れていないかを自分の目で見ること。
"""

from __future__ import annotations

import json
import subprocess
import sys
import urllib.parse
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
CHIPS = {
    "ja": "P2P|MCP でつなぐ|ルームキー 1 本＝1 人|オープンソース",
    "en": "P2P|Connects over MCP|One room key = one person|Open source",
}
OUT = {"ja": ROOT / "site" / "og.png", "en": ROOT / "site" / "en" / "og.png"}


def main() -> int:
    ident = json.loads((ROOT / "site" / "identity.json").read_text(encoding="utf-8"))
    card = (ROOT / "scripts" / "og" / "card.html").as_uri()
    for lang, out in OUT.items():
        q = urllib.parse.urlencode(
            {"name": ident[lang]["name"], "line": ident[lang]["line"], "chips": CHIPS[lang], "lang": lang}
        )
        subprocess.run(
            [
                CHROME,
                "--headless=new",
                "--hide-scrollbars",
                "--force-device-scale-factor=1",
                "--window-size=1200,630",
                f"--screenshot={out}",
                f"{card}?{q}",
            ],
            check=True,
            capture_output=True,
        )
        print(f"{lang}: {out.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
