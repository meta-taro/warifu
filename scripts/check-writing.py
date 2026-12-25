#!/usr/bin/env python3
"""公開リポに書く文（ファイル・コメント・commit の文）を、書く前と commit の前と CI で検める。

    check-writing.py hook                 # Claude Code の PreToolUse（Edit / Write / MultiEdit）。標準入力に JSON
    check-writing.py commit-msg FILE      # これから書く commit の文と、index の差分
    check-writing.py range BASE HEAD      # 送られた commit ごと（CI。GitHub の画面で merge した分もここで見つかる）
    check-writing.py list-required        # 禁止語の一覧が無い・空なら 1（push の前）

止めるもの:
  - 禁止語（人の名前・社内の呼び名）。一覧はリポの外に置く（一覧そのものが人の名前のため）
  - コメントと commit の文に書いた出どころ（「の指示」「の依頼」「の要望」「の指摘」）と、日付だけの括弧
  - 本文の無い commit の文（何をしたかだけでなく、なぜ要るかを書かせる）
  - 足したコメントの塊の数と、commit の文の `コメントの意図:` の行の数の食い違い

当たった語の中身は出さない。CI の記録は公開されるため、出すと検査が漏れ道になる。
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# 一覧の語が正当に要るファイル。照らすと、検査そのものが書けなくなる
EXEMPT = {
    "scripts/check-writing.py",
    "scripts/test-check-writing.py",
}

# 画面の絵を base64 で抱えた計測の報告。英数字の並びが偶然語に当たる
EXEMPT_PREFIX = ("docs/lighthouse/",)

SOURCE_WORDS = re.compile(r"(の指示|の依頼|の要望|の指摘)")
DATE_ONLY = re.compile(r"[（(]\s*(?:\d{4}-)?\d{1,2}-\d{1,2}\s*[）)]")

LINE_COMMENT = {
    ".rs": ("//",),
    ".ts": ("//", "/*", "*"),
    ".js": ("//", "/*", "*"),
    ".mjs": ("//", "/*", "*"),
    ".svelte": ("//", "/*", "*", "<!--"),
    ".css": ("/*", "*"),
    ".html": ("<!--",),
    ".sh": ("#",),
    ".py": ("#",),
    ".yml": ("#",),
    ".yaml": ("#",),
    ".toml": ("#",),
}

TRAILER = re.compile(r"^(Co-Authored-By|Claude-Session|Signed-off-by|着手|見た|コメントの意図)\s*:", re.I)


def deny_file() -> Path:
    given = os.environ.get("WARIFU_DENY_WORDS_FILE")
    return Path(given) if given else Path.home() / ".claude" / "deny-words.txt"


def load_deny() -> list[re.Pattern[str]]:
    words = os.environ.get("OSS_DENY_WORDS")
    if words is None:
        path = deny_file()
        words = path.read_text(encoding="utf-8") if path.is_file() else ""
    return [re.compile(w) for w in (l.strip() for l in words.splitlines()) if w]


def is_comment(path: str, line: str) -> bool:
    heads = LINE_COMMENT.get(Path(path).suffix)
    if not heads:
        return False
    s = line.lstrip()
    if s.startswith("#!"):
        return False
    return s.startswith(heads)


def exempt(rel: str) -> bool:
    return rel in EXEMPT or rel.startswith(EXEMPT_PREFIX)


def text_problems(rel: str, lines: list[str], deny: list[re.Pattern[str]]) -> list[str]:
    """足した行を照らし、当たった所を語の中身なしで返す。"""
    if exempt(rel):
        return []
    out = []
    for n, line in enumerate(lines, 1):
        for i, pat in enumerate(deny, 1):
            if pat.search(line):
                out.append(f"{rel} の足した行 {n}: 禁止語 #{i}")
        if is_comment(rel, line):
            if SOURCE_WORDS.search(line):
                out.append(f"{rel} の足した行 {n}: コメントに出どころ（〜の指示・依頼・要望・指摘）")
            if DATE_ONLY.search(line):
                out.append(f"{rel} の足した行 {n}: コメントに日付だけの括弧（履歴は commit の文へ）")
    return out


def added_lines(old: str, new: str) -> list[str]:
    """new にあって old に無い行。前からある行で止めないため。"""
    pool: dict[str, int] = {}
    for l in old.splitlines():
        pool[l] = pool.get(l, 0) + 1
    out = []
    for l in new.splitlines():
        if pool.get(l, 0) > 0:
            pool[l] -= 1
        else:
            out.append(l)
    return out


def hook(stdin: str) -> int:
    data = json.loads(stdin or "{}")
    tool = data.get("tool_name", "")
    inp = data.get("tool_input") or {}
    path = inp.get("file_path") or ""
    if not path:
        return 0
    try:
        rel = Path(path).resolve().relative_to(ROOT).as_posix()
    except ValueError:
        return 0  # このリポの外（非公開の記録・手元の覚え）は照らさない
    if tool == "Write":
        p = Path(path)
        old = p.read_text(encoding="utf-8", errors="replace") if p.is_file() else ""
        lines = added_lines(old, inp.get("content") or "")
    elif tool == "Edit":
        lines = added_lines(inp.get("old_string") or "", inp.get("new_string") or "")
    elif tool == "MultiEdit":
        lines = []
        for e in inp.get("edits") or []:
            lines += added_lines(e.get("old_string") or "", e.get("new_string") or "")
    else:
        return 0
    problems = text_problems(rel, lines, load_deny())
    if not problems:
        return 0
    print("公開リポに書けない文があります（人の名前・社内の呼び名・出どころは書かず、なぜそうしたかを書く）:", file=sys.stderr)
    for p in problems:
        print(f"  - {p}", file=sys.stderr)
    return 2


def comment_blocks(diff: str) -> list[str]:
    """差分で足したコメントの塊（続いたコメント行を 1 つ）を `ファイル:行` で返す。"""
    blocks: list[str] = []
    path = ""
    ln = 0
    prev = -10
    for raw in diff.splitlines():
        if raw.startswith("+++ "):
            path = raw[6:] if raw.startswith("+++ b/") else ""
            prev = -10
            continue
        if raw.startswith("@@"):
            m = re.search(r"\+(\d+)", raw)
            ln = int(m.group(1)) if m else 0
            prev = -10
            continue
        if not path or exempt(path):
            continue
        if raw.startswith("+") and not raw.startswith("+++"):
            if is_comment(path, raw[1:]):
                if ln != prev + 1:
                    blocks.append(f"{path}:{ln}")
                prev = ln
            ln += 1
    return blocks


def added_by_file(diff: str) -> dict[str, list[str]]:
    out: dict[str, list[str]] = {}
    path = ""
    for raw in diff.splitlines():
        if raw.startswith("+++ "):
            path = raw[6:] if raw.startswith("+++ b/") else ""
        elif path and raw.startswith("+") and not raw.startswith("+++"):
            out.setdefault(path, []).append(raw[1:])
    return out


def message_problems(msg: str, diff: str, deny: list[re.Pattern[str]]) -> list[str]:
    lines = [l for l in msg.splitlines() if not l.startswith("#")]
    while lines and not lines[-1].strip():
        lines.pop()
    out = []
    first = lines[0] if lines else ""
    if re.match(r"^(Merge|Revert) ", first):
        return out
    for n, l in enumerate(lines, 1):
        for i, pat in enumerate(deny, 1):
            if pat.search(l):
                out.append(f"commit の文の {n} 行目: 禁止語 #{i}")
        if SOURCE_WORDS.search(l):
            out.append(f"commit の文の {n} 行目: 出どころ（〜の指示・依頼・要望・指摘）。誰が言ったかは理由にならない")
    intent: list[str] = []
    section: list[str] = []
    in_intent = False
    for l in lines[1:]:
        if l.strip().startswith("コメントの意図:"):
            in_intent = True
            section.append(l)
            continue
        if in_intent and l.startswith("- "):
            intent.append(l)
            section.append(l)
            continue
        in_intent = False
    plain_body = [l for l in lines[1:] if l.strip() and not TRAILER.match(l.strip()) and l not in section]
    if not plain_body:
        out.append("commit の文に本文がありません（何をしたかだけでなく、なぜ要るかを書く）")
    blocks = comment_blocks(diff)
    if len(blocks) != len(intent):
        out.append(
            f"足したコメントは {len(blocks)} 塊、`コメントの意図:` の行は {len(intent)} 行（1 塊ごとに「ファイル:行 → なぜ要るか」を 1 行）"
        )
        for b in blocks:
            out.append(f"  足したコメント: {b}")
    for rel, added in added_by_file(diff).items():
        out += text_problems(rel, added, deny)
    return out


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def report(problems: list[str], where: str) -> int:
    if not problems:
        return 0
    print(f"{where}に、公開リポに書けない文があります:", file=sys.stderr)
    for p in problems:
        print(f"  - {p}", file=sys.stderr)
    return 1


def main(argv: list[str]) -> int:
    cmd = argv[1] if len(argv) > 1 else ""
    if cmd == "hook":
        return hook(sys.stdin.read())
    if cmd == "commit-msg":
        msg = Path(argv[2]).read_text(encoding="utf-8")
        return report(message_problems(msg, git("diff", "--cached", "-U0"), load_deny()), "これから書く commit ")
    if cmd == "range":
        deny = load_deny()
        bad = 0
        for sha in git("rev-list", "--no-merges", f"{argv[2]}..{argv[3]}").split():
            msg = git("log", "-1", "--format=%B", sha)
            diff = git("diff", "-U0", f"{sha}^", sha)
            bad |= report(message_problems(msg, diff, deny), f"commit {sha[:8]} ")
        return bad
    if cmd == "list-required":
        if load_deny():
            return 0
        print(f"禁止語の一覧が無いか空です（{deny_file()}）。空のまま通すと、何も見ていないのに緑になります", file=sys.stderr)
        return 1
    print(__doc__, file=sys.stderr)
    return 64


if __name__ == "__main__":
    sys.exit(main(sys.argv))
