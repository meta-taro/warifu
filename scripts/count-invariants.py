#!/usr/bin/env python3
"""**仕様の条（docs/spec/invariants.tsv）を、状態の語ごとに数える。**

    python3 scripts/count-invariants.py

状態の欄は、決めた語のどれかで始める（後ろに「（…）」で添え書きしてよい）。
決めた語以外・空の欄が 1 つでもあれば、どの条かを並べて 1 で終わる。
数は手で数えない —— 状態の書き方が揃っていないと、数え方で数が変わる（12-25 に 17 と数えたのは誤りだった）。

commit の前（`.githooks/pre-commit`）と CI（`.github/workflows/rust.yml`）で走る。
"""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TSV = ROOT / "docs" / "spec" / "invariants.tsv"

# 状態の語（並びは報告に出す順）。意味：
#   済         試験が守っている（壊すと赤になる）
#   一部       試験はあるが、届いていない所がある（添え書きに何が足りないかを書く）
#   未担保     試験が書けるのに、まだ書いていない
#   人が見る   画面の見た目など、人が見て確かめる条（試験が書けない）
#   作らない   作らないと決めたもの
#   運用の約束 機械と人の使い方の約束（コードで守る条ではない）
#   廃止       もう効いていない条（行は残し、置き換え先を書く）
語 = ["済", "一部", "未担保", "人が見る", "作らない", "運用の約束", "廃止"]


def 状態の語(状態: str) -> str | None:
    for w in 語:
        if 状態 == w or 状態.startswith(w + "（"):
            return w
    return None


def main() -> int:
    行たち = TSV.read_text(encoding="utf-8").splitlines()
    数 = dict.fromkeys(語, 0)
    外れ: list[str] = []
    for n, 行 in enumerate(行たち[1:], start=2):
        if not 行.strip():
            continue
        欄 = 行.split("\t")
        if len(欄) != 5:
            外れ.append(f"{n} 行目: 欄が 5 つでない（{len(欄)} 個）")
            continue
        w = 状態の語(欄[4].strip())
        if w is None:
            外れ.append(f"{欄[0]}: 状態「{欄[4]}」は決めた語（{'・'.join(語)}）で始まっていない")
            continue
        数[w] += 1
    if 外れ:
        print("仕様の条の状態が、決めた語になっていません（scripts/count-invariants.py）：")
        for x in 外れ:
            print(f"  - {x}")
        return 1
    print("仕様の条の状態: " + "・".join(f"{w} {数[w]}" for w in 語) + f"（計 {sum(数.values())}）")
    return 0


if __name__ == "__main__":
    sys.exit(main())
