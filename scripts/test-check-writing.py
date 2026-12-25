#!/usr/bin/env python3
"""scripts/check-writing.py の試験。禁止語は架空の語だけを使う（本物の一覧はリポの外）。"""

from __future__ import annotations

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
SCRIPT = HERE / "check-writing.py"
WORDS = "架空太郎\nacme[.]example\n"

spec = importlib.util.spec_from_file_location("check_writing", SCRIPT)
cw = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cw)
DENY = [__import__("re").compile(w) for w in WORDS.split()]


def run_hook(payload: dict, words: str = WORDS) -> int:
    env = {**os.environ, "OSS_DENY_WORDS": words}
    r = subprocess.run(
        [sys.executable, str(SCRIPT), "hook"],
        input=json.dumps(payload),
        text=True,
        capture_output=True,
        env=env,
    )
    assert "架空太郎" not in r.stderr, "当たった語を出してはいけない"
    return r.returncode


def edit(path: str, old: str, new: str) -> dict:
    return {"tool_name": "Edit", "tool_input": {"file_path": str(ROOT / path), "old_string": old, "new_string": new}}


class 書き込み前のフック(unittest.TestCase):
    def test_禁止語を足すと止まる(self):
        self.assertEqual(run_hook(edit("src/a.rs", "", "let x = \"架空太郎\";")), 2)

    def test_禁止語が無ければ通る(self):
        self.assertEqual(run_hook(edit("src/a.rs", "", "let x = 1;")), 0)

    def test_コメントの出どころは止まる(self):
        self.assertEqual(run_hook(edit("src/a.rs", "", "// 席の依頼で足した")), 2)
        self.assertEqual(run_hook(edit("src/a.ts", "", " * 人の指摘で直した")), 2)

    def test_コメントの日付だけの括弧は止まる(self):
        self.assertEqual(run_hook(edit("src/a.rs", "", "// 足した（2026-12-25）")), 2)

    def test_前からある行は照らさない(self):
        old = "// 席の依頼で足した\nlet x = 1;"
        self.assertEqual(run_hook(edit("src/a.rs", old, old + "\nlet y = 2;")), 0)

    def test_MultiEdit_も照らす(self):
        p = {"tool_name": "MultiEdit", "tool_input": {"file_path": str(ROOT / "a.md"), "edits": [{"old_string": "", "new_string": "acme.example"}]}}
        self.assertEqual(run_hook(p), 2)

    def test_Write_は前の中身に無い行だけ照らす(self):
        with tempfile.NamedTemporaryFile("w", suffix=".rs", dir=ROOT, delete=False) as f:
            f.write("// 席の依頼で足した\n")
        try:
            p = {"tool_name": "Write", "tool_input": {"file_path": f.name, "content": "// 席の依頼で足した\nfn a() {}\n"}}
            self.assertEqual(run_hook(p), 0)
            p["tool_input"]["content"] += "// 架空太郎\n"
            self.assertEqual(run_hook(p), 2)
        finally:
            os.unlink(f.name)

    def test_リポの外は照らさない(self):
        p = {"tool_name": "Write", "tool_input": {"file_path": "/nonexistent-outside/a.md", "content": "架空太郎"}}
        self.assertEqual(run_hook(p), 0)


DIFF_ONE_COMMENT = """diff --git a/src/a.rs b/src/a.rs
+++ b/src/a.rs
@@ -0,0 +1,3 @@
+// 閉じる前に待つ。先に閉じると相手の返りが落ちる
+// （相手は 1 秒まで遅れる）
+fn a() {}
"""


class commit_の文(unittest.TestCase):
    def test_禁止語入りは止まる(self):
        self.assertTrue(cw.message_problems("fix: 架空太郎 の席を直す\n\n落ちるので直す\n", "", DENY))

    def test_出どころ入りは止まる(self):
        self.assertTrue(cw.message_problems("fix: 席の依頼で直す\n\n落ちるので直す\n", "", DENY))

    def test_本文なしは止まる(self):
        self.assertTrue(cw.message_problems("fix: 直す\n\nCo-Authored-By: x <noreply@example.com>\n", "", DENY))

    def test_理由つきの文は通る(self):
        self.assertEqual(cw.message_problems("fix: 直す\n\n閉じる前に落ちるため、待ってから閉じる\n", "", DENY), [])

    def test_コメントを足したのに意図の節が無ければ止まる(self):
        self.assertTrue(cw.message_problems("fix: 直す\n\n落ちるので直す\n", DIFF_ONE_COMMENT, DENY))

    def test_コメントの塊と意図の行の数が合えば通る(self):
        msg = "fix: 直す\n\n落ちるので直す\n\nコメントの意図:\n- src/a.rs:1 → 待つ理由はコードから読めない\n"
        self.assertEqual(cw.message_problems(msg, DIFF_ONE_COMMENT, DENY), [])

    def test_意図の行が多くても止まる(self):
        msg = "fix: 直す\n\n落ちるので直す\n\nコメントの意図:\n- src/a.rs:1 → a\n- src/a.rs:2 → b\n"
        self.assertTrue(cw.message_problems(msg, DIFF_ONE_COMMENT, DENY))


class 一覧が空(unittest.TestCase):
    def test_一覧が空なら_list_required_は落ちる(self):
        env = {**os.environ, "OSS_DENY_WORDS": ""}
        r = subprocess.run([sys.executable, str(SCRIPT), "list-required"], env=env, capture_output=True)
        self.assertEqual(r.returncode, 1)

    def test_一覧があれば通る(self):
        env = {**os.environ, "OSS_DENY_WORDS": WORDS}
        r = subprocess.run([sys.executable, str(SCRIPT), "list-required"], env=env, capture_output=True)
        self.assertEqual(r.returncode, 0)


if __name__ == "__main__":
    unittest.main()
