# 配る手順

> **ここに秘密情報を書かない。**証明書・パスワード・API キーは**人が入れる**（product-baseline §14）。
> この文書に載っているのは**変数の名前と手順だけ**である。

---

## まず — **Windows と macOS はまったく違う**

**同じ「署名」でも、要求の強さが違う。**混ぜて考えると、どちらかで判断を誤る。

| | Windows | macOS |
|---|---|---|
| **手元で建てて自分で使う** | 何も要らない | 何も要らない |
| **ダウンロードして開く** | **SmartScreen が警告を出す。**「詳細情報 → 実行」で通せる | **Gatekeeper が「壊れている」と言って開かない** |
| 証明書 | **必須ではない**（警告が減るだけ） | **実質必須** |
| 費用 | 署名するなら OV / EV 証明書（有料） | 開発者プログラム（有料） |

**md-business や dbboard が Windows で動いているのは、これで説明が付く。**
Windows は署名が無くても実行でき、**手元で建てたものはダウンロード印（MOTW）が
付かないので警告すら出ない。**

**macOS も手元で建てたものは普通に動く。**詰まるのは**ダウンロードして開いたとき**だけである。

---

## macOS — 何が要るか

ダウンロードページに `.dmg` を置く場合、**署名と公証の両方が要る。**
片方でも欠けると、**落とした人の Mac は「壊れている」と言って開かない。**

| | 何 | 誰が |
|---|---|---|
| 1 | **Developer ID Application** の証明書 | **人**（Apple の開発者ポータルで発行） |
| 2 | 公証（notarize）のための Apple ID と **app 用パスワード**、Team ID | **人** |
| 3 | `.dmg` を作る・署名する・公証する・ステープルする | 自動（`release.yml`） |

**「Apple Distribution」では配れない。**あれは App Store / TestFlight 用である。
**ダウンロード配布には Developer ID Application が要る。**名前が似ているので取り違えやすい。

---

## 1. 証明書を作る（人）

Apple の開発者ポータル → Certificates → **Developer ID Application** を作る。
できたものをキーチェーンへ入れ、**`.p12` として書き出す**（パスワードを付ける）。

```bash
security find-identity -v -p codesigning   # 出てくることを確かめる
```

---

## 2. 公証の材料を用意する（人）

- **Apple ID**（開発者アカウントのもの）
- **app 用パスワード** — Apple ID の管理画面で作る。**通常のパスワードではない**
- **Team ID** — 開発者ポータルで確認できる

---

## 3. GitHub の Secrets へ入れる（人）

リポジトリの Settings → Secrets and variables → Actions。**名前は下のとおり。**

| 名前 | 中身 |
|---|---|
| `APPLE_SIGNING_IDENTITY` | `Developer ID Application: …` の文字列 |
| `APPLE_CERTIFICATE` | `.p12` を base64 にしたもの |
| `APPLE_CERTIFICATE_PASSWORD` | その `.p12` のパスワード |
| `APPLE_ID` | Apple ID |
| `APPLE_PASSWORD` | **app 用パスワード** |
| `APPLE_TEAM_ID` | Team ID |

**AI はここに触らない。**値を作らず、置かず、ログにも書き写さない。

---

## 3.5 出す前の関門（**タグを打つ前に 1 回**・2026-10-24）

```bash
scripts/release-gate.sh            # Cargo.toml の版で見る
scripts/release-gate.sh 0.1.40     # 版を言って見る（bump していなければ落ちる）
```

見るのは 7 つ。**全部通ってからタグを打つ**（打つのは人・`push` も人）。

| | 落ちる条件 |
|---|---|
| 版 | `Cargo.toml` の版が言った版と違う（`scripts/bump-version.py` で上げる） |
| 木 | commit していない変更がある |
| CHANGELOG | その版の節が無い／節に「作業中」が残っている |
| 互換 | 線の形（`warifu-meeting` の Notice・机の線・CLI の引数）が前のタグから動いているのに、節に「互換」の記述が無い。**切れないなら「互換：切れない」と 1 行書く**。切れるなら、配る前に各機械へ 1 行知らせる |
| 文書 | 配布の文書の版が合わない（`check-doc-version.py`）／公開してはいけない語がある |
| 試験 | workspace・画面側 Rust・画面の型・vitest のどれかが落ちる |
| README と LP | `README.md`・`README.ja.md`・`site/index.html` に、出す版と違う版数がある／指す絵がリポに無い／絵の代わりの仮の文が見える所にある／LP が配る物を探す名前の形（`.dmg`・`_x64-setup.exe`・`_arm64-setup.exe`・`_x64_*.msi`）が前のタグの Release に当たらない／CHANGELOG の節に `- README・LP：` の行が無い（`check-readme-lp.py`）。**この行には、入れ方・機能の説明・画面の写真を見て、変えたなら何を、変えないならなぜかを書く。**画面の見た目を変えた版では、写真を撮り直したかも書く |

バグが頻発した版（0.1.32〜0.1.39）は、どれもこの関門を通さずに出していた。
**関門に無い落ち方が出たら、関門に足す**（`docs/spec/invariants.tsv` に条を足し、試験で守る）。

---

## 4. 作る

タグを打つか、Actions から `release` を手で起動する。

```bash
git tag v0.1.0-alpha && git push origin v0.1.0-alpha
```

**材料が揃っていなければ、署名せずに作る。**ただし**黙って作らない** —
「配れない `.dmg` ができた」と警告が出る。**それを配らないこと。**

出来たものは Actions の成果物（`warifu-macos-dmg`）から落とせる。

---

## 5. 確かめる（**落とす側と同じ経路で**）

**作った本人の Mac では、署名が壊れていても開けてしまうことがある。**
必ず**別の Mac へダウンロードして**開く。

```bash
spctl -a -vv -t install warifu.dmg    # accepted と出ること
xcrun stapler validate warifu.dmg     # 公証が貼られていること
```

---

## Windows — いまどうなっているか

**そもそも建たない**（`decisions.md` **D40**）。上流の依存衝突で、こちらでは直せない。

建つようになったら、配り方はこうなる。

| | |
|---|---|
| **署名なしで配る** | できる。**SmartScreen の警告が出る**が、「詳細情報 → 実行」で通せる |
| 署名して配る | 警告が減る。OV 証明書で減り、EV 証明書ならほぼ出ない。**どちらも有料** |

**まず署名なしで配って構わない。**macOS と違い、**開けなくなることは無い。**

---

## 開発中に許可を何度も聞かれるのは、別の話

**配布とは関係ない。**建て直すたびに ad-hoc 署名が変わり、macOS が
**別のアプリだと思って聞き直す**ために起きる（`docs/trial.ja.md`）。
手元の証明書で署名すれば止まる。

---

## まだ無いもの

| | |
|---|---|
| **Windows** | **建たない**（`decisions.md` **D40**）。上流の依存衝突 |
| **自動更新の署名鍵** | minisign の鍵が未生成（**D36**）。鍵ができるまで更新は配れない |
| **Developer ID の証明書** | **持っていない**（2026-09-04 に実測。あるのは Distribution と Development だけ） |
