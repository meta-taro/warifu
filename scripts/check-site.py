#!/usr/bin/env python3
"""**配布ページ（site/）の頭と名乗りが、崩れていないか**を見る。

    python3 scripts/check-site.py

commit の前（site/・README・server.json を触ったとき）と、Pages に出す前（.github/workflows/pages.yml）に走る。
1 つでも外れたら 1 で終わり、何が外れたかを並べる。

見るもの：
  1. 名乗り：site/identity.json の名前・一行・説明が、日英のページの title・description・og・twitter・JSON-LD、
     llms.txt、README の冒頭、server.json と同じ
  2. ページの頭：canonical と og:url が同じ・hreflang が ja / en / x-default の 3 本・robots・sitemap と llms.txt への道・
     解析（GA4）・lang。Search Console の確認タグは日本語のトップにだけある
  3. 札の絵：og:image がリポに在り、og:image:alt がある
  4. JSON-LD：JSON として読め、WebSite・SoftwareApplication（無料）・FAQPage がある。FAQ の問いと答えが本文にもある
  5. 地図：site/ の HTML のページが sitemap.xml に全部載り、それぞれに日英の対応がある
  6. 解析を使っていることを、ページの足元に書いてある
"""

from __future__ import annotations

import html
import json
import re
import sys
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
BASE = "https://meta-taro.github.io/warifu/"
PAGES = {"ja": (SITE / "index.html", BASE), "en": (SITE / "en" / "index.html", BASE + "en/")}
GA_ID = "G-NQTG8SG4W4"
ROBOTS = "index,follow,max-image-preview:large"


class Head(HTMLParser):
    """頭の meta・link・title と、JSON-LD、本文の字を拾う。"""

    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.meta: dict[str, list[str]] = {}
        self.links: list[dict[str, str]] = []
        self.scripts: list[dict[str, str]] = []
        self.ldjson: list[str] = []
        self.title = ""
        self.lang = ""
        self.ids: set[str] = set()
        self.body_text: list[str] = []
        self._in: str | None = None
        self._in_body = False

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        a = {k: (v or "") for k, v in attrs}
        if "id" in a:
            self.ids.add(a["id"])
        if tag == "html":
            self.lang = a.get("lang", "")
        elif tag == "meta":
            key = a.get("name") or a.get("property")
            if key:
                self.meta.setdefault(key, []).append(a.get("content", ""))
        elif tag == "link":
            self.links.append(a)
        elif tag == "script":
            self.scripts.append(a)
            self._in = "ld" if a.get("type") == "application/ld+json" else "script"
        elif tag == "title":
            self._in = "title"
        elif tag == "body":
            self._in_body = True
        elif tag == "style":
            self._in = "style"

    def handle_endtag(self, tag: str) -> None:
        if tag in ("script", "title", "style"):
            self._in = None

    def handle_data(self, data: str) -> None:
        if self._in == "ld":
            self.ldjson.append(data)
        elif self._in == "title":
            self.title += data
        elif self._in_body and self._in is None:
            self.body_text.append(data)

    def one(self, key: str) -> str | None:
        v = self.meta.get(key)
        return v[0] if v and len(v) == 1 else None

    def link(self, rel: str, **match: str) -> list[dict[str, str]]:
        return [l for l in self.links if l.get("rel") == rel and all(l.get(k) == v for k, v in match.items())]


def squash(s: str) -> str:
    return re.sub(r"\s+", " ", s).strip()


def check_page(lang: str, ident: dict, bad: list[str]) -> Head:
    path, url = PAGES[lang]
    where = path.relative_to(ROOT)
    if not path.exists():
        bad.append(f"{where}: ページが無い")
        return Head()
    h = Head()
    h.feed(path.read_text(encoding="utf-8"))
    me = ident[lang]
    name, line, desc = me["name"], me["line"], me["description"]

    def want(what: str, got: str | None, expect: str) -> None:
        if got != expect:
            bad.append(f"{where}: {what} が名乗りの正本と違う\n    正本: {expect}\n    いま: {got}")

    # 1. 名乗り
    title = squash(h.title)
    if name not in title or line not in title:
        bad.append(f"{where}: title に名前と一行が入っていない（{title}）")
    for key in ("description", "og:description", "twitter:description"):
        want(key, h.one(key), desc)
    for key in ("og:title", "twitter:title"):
        want(key, h.one(key), title)
    want("og:site_name", h.one("og:site_name"), name)
    if lang == "en" and len(desc) < 70:
        bad.append(f"{where}: 英語の description が 70 字に足りない（{len(desc)} 字）")

    # 2. ページの頭
    if h.lang != lang:
        bad.append(f"{where}: <html lang> が {lang} でない（{h.lang}）")
    canon = [l.get("href") for l in h.link("canonical")]
    if canon != [url]:
        bad.append(f"{where}: canonical が {url} の 1 本でない（{canon}）")
    want("og:url", h.one("og:url"), url)
    alts = {l.get("hreflang"): l.get("href") for l in h.link("alternate") if l.get("hreflang")}
    expect_alts = {"ja": PAGES["ja"][1], "en": PAGES["en"][1], "x-default": PAGES["ja"][1]}
    if alts != expect_alts:
        bad.append(f"{where}: hreflang が ja・en・x-default の 3 本でない（{alts}）")
    want("robots", h.one("robots"), ROBOTS)
    if not h.link("sitemap", href=BASE + "sitemap.xml"):
        bad.append(f"{where}: <link rel=\"sitemap\"> が無い")
    if not h.link("alternate", type="text/markdown", href=BASE + "llms.txt"):
        bad.append(f"{where}: llms.txt への <link> が無い")
    if not any(s.get("src", "").endswith(f"gtag/js?id={GA_ID}") for s in h.scripts):
        bad.append(f"{where}: GA4（{GA_ID}）の gtag が無い")
    if not any(s.get("src", "").endswith("analytics.js") for s in h.scripts):
        bad.append(f"{where}: analytics.js を読んでいない")
    verify = h.meta.get("google-site-verification", [])
    if lang == "ja" and len(verify) != 1:
        bad.append(f"{where}: Search Console の確認タグがトップに 1 つでない（{len(verify)}）")
    if lang != "ja" and verify:
        bad.append(f"{where}: Search Console の確認タグはトップ（日本語）にだけ置く")

    # 3. 札の絵
    img = h.one("og:image")
    if not img or not img.startswith(BASE):
        bad.append(f"{where}: og:image が配布ページの絶対 URL でない（{img}）")
    elif not (SITE / img[len(BASE):]).exists():
        bad.append(f"{where}: og:image の絵がリポに無い（site/{img[len(BASE):]}）")
    if h.one("twitter:image") != img:
        bad.append(f"{where}: twitter:image が og:image と違う")
    if not h.one("og:image:alt"):
        bad.append(f"{where}: og:image:alt が無い")

    # 4. JSON-LD
    check_ld(where, h, me, url, bad)

    # 6. 解析を使っていると書く
    if "analytics" not in h.ids:
        bad.append(f"{where}: 足元に解析を使っていることの説明（id=\"analytics\"）が無い")
    return h


def check_ld(where: Path, h: Head, me: dict, url: str, bad: list[str]) -> None:
    if len(h.ldjson) != 1:
        bad.append(f"{where}: JSON-LD が 1 つでない（{len(h.ldjson)}）")
        return
    try:
        ld = json.loads("".join(h.ldjson))
    except json.JSONDecodeError as e:
        bad.append(f"{where}: JSON-LD が JSON として読めない（{e}）")
        return
    graph = {n.get("@type"): n for n in ld.get("@graph", [])}
    for t in ("WebSite", "SoftwareApplication", "FAQPage"):
        if t not in graph:
            bad.append(f"{where}: JSON-LD に {t} が無い")
    app = graph.get("SoftwareApplication", {})
    if app.get("name") != me["name"] or app.get("description") != me["description"]:
        bad.append(f"{where}: JSON-LD の SoftwareApplication の名前か説明が、名乗りの正本と違う")
    if app.get("url") != url:
        bad.append(f"{where}: JSON-LD の url が {url} でない")
    if app.get("offers", {}).get("price") != "0":
        bad.append(f"{where}: JSON-LD の Offer が無料（price 0）でない")
    site = graph.get("WebSite", {})
    if site.get("name") != me["name"] or site.get("description") != me["line"]:
        bad.append(f"{where}: JSON-LD の WebSite の名前か一行が、名乗りの正本と違う")
    body = squash(html.unescape(" ".join(h.body_text)))
    for q in graph.get("FAQPage", {}).get("mainEntity", []):
        for text in (q.get("name", ""), q.get("acceptedAnswer", {}).get("text", "")):
            if squash(text) not in body:
                bad.append(f"{where}: JSON-LD の FAQ の文が本文に無い（{text[:40]}…）")


def check_sitemap(bad: list[str]) -> None:
    path = SITE / "sitemap.xml"
    if not path.exists():
        bad.append("site/sitemap.xml が無い")
        return
    text = path.read_text(encoding="utf-8")
    locs = re.findall(r"<loc>([^<]+)</loc>", text)
    pages = sorted(SITE.rglob("index.html"))
    for p in pages:
        rel = p.parent.relative_to(SITE).as_posix()
        url = BASE if rel == "." else f"{BASE}{rel}/"
        if url not in locs:
            bad.append(f"site/sitemap.xml: {url} が載っていない")
    for block in re.findall(r"<url>(.*?)</url>", text, re.S):
        langs = sorted(re.findall(r'hreflang="([^"]+)"', block))
        if langs != ["en", "ja", "x-default"]:
            bad.append(f"site/sitemap.xml: 日英の対応（xhtml:link）が 3 本でない url がある（{langs}）")


def check_outside(ident: dict, bad: list[str]) -> None:
    llms = SITE / "llms.txt"
    text = llms.read_text(encoding="utf-8") if llms.exists() else ""
    if f"> {ident['en']['line']}" not in text or ident["en"]["description"] not in text:
        bad.append("site/llms.txt: 冒頭の一行と説明が、名乗りの正本（英語）と違う")
    for readme, lang in ((ROOT / "README.md", "en"), (ROOT / "README.ja.md", "ja")):
        head = "\n".join(readme.read_text(encoding="utf-8").splitlines()[:12])
        if f"**{ident[lang]['line']}**" not in head or ident[lang]["description"] not in head:
            bad.append(f"{readme.name}: 冒頭に名乗りの正本の一行と説明が無い")
    server = json.loads((ROOT / "server.json").read_text(encoding="utf-8"))
    if server.get("description") != ident["en"]["line"]:
        bad.append("server.json: description が名乗りの正本（英語の一行）と違う")


def main() -> int:
    ident = json.loads((SITE / "identity.json").read_text(encoding="utf-8"))
    bad: list[str] = []
    for lang in PAGES:
        check_page(lang, ident, bad)
    check_sitemap(bad)
    check_outside(ident, bad)
    if bad:
        print("配布ページの頭と名乗りが崩れています（scripts/check-site.py）：")
        for b in bad:
            print(f"  - {b}")
        return 1
    print("配布ページの頭と名乗り: 問題なし")
    return 0


if __name__ == "__main__":
    sys.exit(main())
