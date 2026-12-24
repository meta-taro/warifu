#!/usr/bin/env python3
"""**README と配布ページ（LP）が、出す版に追いついているか**を見る（0.1.73）。

出す前の関門（scripts/release-gate.sh）から呼ぶ。1 つでも外れたら 1 で終わる。

    python3 scripts/check-readme-lp.py 0.1.73
    python3 scripts/check-readme-lp.py 0.1.73 --assets-from v0.1.72   # 配る物の名前を前の版で照らす

見るもの：
  1. 版数：README（英・日）と LP の見える文に版数が書いてあれば、出す版と同じ
  2. 画面の写真：README と LP が指す絵が、リポに在る。絵の代わりの仮の文（「〜の絵：」）が見える所に無い
  3. ダウンロードの行き先：LP が配る物を探す名前の形（.dmg・_x64-setup.exe・_arm64-setup.exe・_x64_*.msi）が、
     実際に配った物の名前に当たる（--assets-from の版の Release を gh で見る）
  4. 入れ方と機能の説明：CHANGELOG のその版の節に「README・LP：」の行がある。
     変えたなら何を、変えないならなぜかを 1 行で書く（機械には説明の中身の正しさまでは分からないので、
     版ごとに人かエージェントが見たことを書かせる）。画面の見た目を変えた版では、写真を撮り直したかも書く

覚えていたら見る、にしないための仕組み。外れたら直してから出す。
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
READMES = [ROOT / "README.md", ROOT / "README.ja.md"]
LPS = [ROOT / "site" / "index.html", ROOT / "site" / "en" / "index.html"]

# LP の script が配る物を探す形（site/page.js の「探す」と同じにする）
ASSET_PATTERNS = {
    ".dmg": re.compile(r"\.dmg$"),
    "_x64-setup.exe": re.compile(r"_x64-setup\.exe$"),
    "_arm64-setup.exe": re.compile(r"_arm64-setup\.exe$"),
    "_x64_*.msi": re.compile(r"_x64_[^_]+\.msi$"),
}

VERSION_RE = re.compile(r"(?<![\w.])v?(\d+\.\d+\.\d+)(?![\w.])")


def visible_html(text: str) -> str:
    """コメント・script・style を抜いた、人に見える側の HTML。"""
    text = re.sub(r"<!--.*?-->", "", text, flags=re.S)
    text = re.sub(r"<script\b.*?</script>", "", text, flags=re.S | re.I)
    return re.sub(r"<style\b.*?</style>", "", text, flags=re.S | re.I)


def visible_md(text: str) -> str:
    return re.sub(r"<!--.*?-->", "", text, flags=re.S)


def check_versions(version: str, docs: dict[Path, str]) -> list[str]:
    bad = []
    for path, text in docs.items():
        for m in VERSION_RE.finditer(text):
            found = m.group(1)
            # 0. で始まる 3 つ組だけを版として見る（IP の例や日付は形が違う）
            if found.startswith("0.") and found != version:
                bad.append(f"{path.relative_to(ROOT)} に版 {found} がある（出すのは {version}）")
    return bad


def check_images(docs: dict[Path, str]) -> list[str]:
    bad = []
    for path, text in docs.items():
        refs = re.findall(r"\]\(([^)\s]+\.(?:png|jpe?g|gif|svg|webp))\)", text)
        refs += re.findall(r"""\bsrc=["']([^"']+\.(?:png|jpe?g|gif|svg|webp))["']""", text)
        for ref in refs:
            if re.match(r"https?://", ref):
                continue
            if not (path.parent / ref).resolve().is_file():
                bad.append(f"{path.relative_to(ROOT)} が指す絵 {ref} がリポに無い")
        if re.search(r"の絵[：:]", text):
            bad.append(f"{path.relative_to(ROOT)} の見える所に、絵の代わりの仮の文（「〜の絵：」）がある")
    return bad


def check_assets(tag: str) -> list[str]:
    try:
        out = subprocess.run(
            ["gh", "release", "view", tag, "--json", "assets"],
            cwd=ROOT, capture_output=True, text=True, check=True,
        ).stdout
    except (OSError, subprocess.CalledProcessError) as e:
        return [f"{tag} の Release を gh で見られない（{e.__class__.__name__}）"]
    names = [a["name"] for a in json.loads(out)["assets"]]
    return [
        f"LP は {label} の形で配る物を探すが、{tag} に当たる物が無い"
        for label, pat in ASSET_PATTERNS.items()
        if not any(pat.search(n) for n in names)
    ]


def check_changelog(version: str) -> list[str]:
    text = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    m = re.search(rf"^## v{re.escape(version)}\b.*?(?=^## v|\Z)", text, flags=re.S | re.M)
    if not m:
        return [f"CHANGELOG に v{version} の節が無い"]
    if not re.search(r"^- README・LP：\S", m.group(0), flags=re.M):
        return [
            f"CHANGELOG の v{version} の節に「- README・LP：」の行が無い"
            "（入れ方・機能の説明・画面の写真を見て、変えたなら何を、変えないならなぜかを 1 行で）"
        ]
    return []


def main(argv: list[str]) -> int:
    if not argv or argv[0].startswith("-"):
        print(__doc__)
        return 2
    version = argv[0].removeprefix("v")
    tag = argv[argv.index("--assets-from") + 1] if "--assets-from" in argv else None

    docs = {p: visible_md(p.read_text(encoding="utf-8")) for p in READMES}
    for lp in LPS:
        docs[lp] = visible_html(lp.read_text(encoding="utf-8"))

    bad = check_versions(version, docs) + check_images(docs) + check_changelog(version)
    if tag:
        bad += check_assets(tag)
    for b in bad:
        print(f"  x {b}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
