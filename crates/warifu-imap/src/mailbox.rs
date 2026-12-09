//! 受信箱。**未読を取るが、読んだ印は付けない。**

use core::fmt;

use async_imap::Session;
use futures::StreamExt as _;
use tokio::io::{AsyncRead, AsyncWrite};
use warifu_read::Received;

use crate::boxes::{
    ごみか迷惑か, ラベルを読む, 修正utf7を解く, 同じ通をまとめる, 箱の印, 箱の名, 読む箱, 通の所,
    開く箱, 開く箱を決める,
};
use crate::convert::{
    人が読む形にする, 仕分けて直す, 見出し, 見出しにする, 送った見出し, 送った見出しにする,
    開いた通,
};
use crate::{Account, Error, to_received};

/// 一度に取り込む上限の既定。
///
/// 上限を置くのは、**受信箱が大きい人が最初の 1 回で止まらないため**。
/// 全部取るという選択肢は置かない。
pub const DEFAULT_LIMIT: usize = 50;

/// 繋がった受信箱。
///
/// 流れを差し替えられるようにしてあるので、**繋がらない環境でも試験が走る**（baseline §4）。
pub struct Mailbox<T: AsyncRead + AsyncWrite + Unpin + fmt::Debug + Send> {
    session: Session<T>,
}

impl<T: AsyncRead + AsyncWrite + Unpin + fmt::Debug + Send> Mailbox<T> {
    /// 繋ぎ先を使ってログインする。
    ///
    /// **パスワードは [`Account`] の外へ出ない。**呼ぶ側が触らずに済む形にしてある。
    pub async fn open(stream: T, account: &Account) -> Result<Self, Error> {
        Self::login(stream, account.user(), account.password()).await
    }

    /// 利用者名とパスワードを直に渡してログインする。
    ///
    /// 通常は [`Mailbox::open`] を使うこと。**こちらは秘密情報が呼ぶ側の変数に載る。**
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]。**理由に資格情報を載せない。**
    pub async fn login(stream: T, user: &str, password: &str) -> Result<Self, Error> {
        let client = async_imap::Client::new(stream);
        let session = client
            .login(user, password)
            .await
            // 下の層の文言には利用者名が入りうるので、**そのまま載せない**
            .map_err(|(e, _)| Error::Imap(伏せる(&e.to_string(), user)))?;
        Ok(Self { session })
    }

    /// 未読を取り込む。
    ///
    /// `received_at` は**こちらの時計**で、呼ぶ側が渡す（`Date` ヘッダを使わない・**D22**）。
    /// 1 回の取り込みぶんは同じ時刻になる。
    ///
    /// # 読んだ印を付けない
    ///
    /// `BODY.PEEK[]` を使う。`BODY[]` にすると**サーバ側で既読になる。**
    /// 人がまだ見ていないものを、取り込んだだけで既読にしてはいけない。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`] / [`Error::Unparsable`] / [`Error::NoSender`]。
    /// **1 通が読めなくても、そこで全部を止める。**黙って捨てると、
    /// 取り込めていない通が誰にも見えなくなる。
    pub async fn fetch_unseen(
        &mut self,
        limit: usize,
        received_at: u64,
    ) -> Result<Vec<Received>, Error> {
        self.読むだけで開く("INBOX").await?;

        let mut 番号: Vec<u32> = self
            .session
            .search("UNSEEN")
            .await
            .map_err(|e| Error::Imap(e.to_string()))?
            .into_iter()
            .collect();
        if 番号.is_empty() {
            return Ok(Vec::new());
        }
        // 新しいほうから取る。古い順に並べてから後ろを切る
        番号.sort_unstable();
        let 取る = &番号[番号.len().saturating_sub(limit)..];
        let 並び = 取る
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");

        let mut 流れ = self
            .session
            .fetch(並び, "BODY.PEEK[]")
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;

        let mut 届いた = Vec::new();
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            let Some(生) = 一通.body() else { continue };
            届いた.push(to_received(生, received_at)?);
        }
        Ok(届いた)
    }

    /// **一覧**（0.1.44）。新しいほうから `件数` 通の、**ヘッダだけ**を返す（新しい順）。
    ///
    /// 本文は取らない（`BODY.PEEK[HEADER]`）。既読の印も付けない。
    /// 時刻は**サーバが受け取った時刻**（`INTERNALDATE`）で、相手の `Date` ではない。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]。ヘッダの読めない通は [`Error::Unparsable`] / [`Error::NoSender`] で止める。
    pub async fn 一覧(&mut self, 件数: usize) -> Result<Vec<見出し>, Error> {
        let 全部 = self.読むだけで開く("INBOX").await?;
        if 全部 == 0 || 件数 == 0 {
            return Ok(Vec::new());
        }
        let 件数 = u32::try_from(件数).unwrap_or(u32::MAX);
        let 先頭 = 全部.saturating_sub(件数) + 1;
        let mut 流れ = self
            .session
            .fetch(
                format!("{先頭}:{全部}"),
                "(UID FLAGS INTERNALDATE BODY.PEEK[HEADER])",
            )
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        let mut 行 = Vec::new();
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            let (Some(uid), Some(ヘッダ)) = (一通.uid, 一通.header()) else {
                return Err(Error::Imap("UID かヘッダが返りませんでした".to_owned()));
            };
            let 既読 = 一通
                .flags()
                .any(|f| matches!(f, async_imap::types::Flag::Seen));
            let 届いた = 一通.internal_date().map(|d| d.timestamp());
            行.push(見出しにする(uid, ヘッダ, 届いた, 既読)?);
        }
        行.reverse();
        Ok(行)
    }

    /// **新しいほうから `件数` 通を、本文ごと取る**（0.1.44・エージェントの `inbox_list` のため）。新しい順に返す。
    ///
    /// `BODY.PEEK[]` なので**既読にしない。**時刻はサーバが受け取った時刻（`INTERNALDATE`）で、
    /// 取れなければ `今` を使う（相手の `Date` は使わない）。
    ///
    /// 1 通ごとに、**ヘッダだけから付けた仕分けの札**を添える（`受け手` は [`crate::受け手を推す`] の値）。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`] / [`Error::Unparsable`] / [`Error::NoSender`]。**1 通が読めなくても全部を止める**
    /// （[`Mailbox::fetch_unseen`] と同じ。黙って捨てると、取り込めていない通が誰にも見えない）。
    pub async fn 新しい順に取る(
        &mut self,
        件数: usize,
        今: u64,
        受け手: Option<&str>,
    ) -> Result<Vec<Received>, Error> {
        let 全部 = self.読むだけで開く("INBOX").await?;
        if 全部 == 0 || 件数 == 0 {
            return Ok(Vec::new());
        }
        let 件数 = u32::try_from(件数).unwrap_or(u32::MAX);
        let 先頭 = 全部.saturating_sub(件数) + 1;
        let mut 流れ = self
            .session
            .fetch(format!("{先頭}:{全部}"), "(INTERNALDATE BODY.PEEK[])")
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        let mut 通 = Vec::new();
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            let Some(生) = 一通.body() else { continue };
            let 時 = 一通
                .internal_date()
                .and_then(|d| u64::try_from(d.timestamp()).ok())
                .unwrap_or(今);
            通.push(仕分けて直す(生, 時, 受け手)?);
        }
        通.reverse();
        Ok(通)
    }

    /// **1 通を開く**（0.1.44）。`BODY.PEEK[]` で取るので**既読にしない。**
    ///
    /// 返りは**人が読む形**（文字の本文・外の画像の数・添付の名前）。エージェントへは渡さない。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]（その UID が無いときも）/ [`Error::Unparsable`] / [`Error::NoSender`]。
    pub async fn 開く(&mut self, uid: u32) -> Result<開いた通, Error> {
        self.読むだけで開く("INBOX").await?;
        let mut 流れ = self
            .session
            .uid_fetch(uid.to_string(), "BODY.PEEK[]")
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            if let Some(生) = 一通.body() {
                return 人が読む形にする(生);
            }
        }
        Err(Error::Imap(format!("UID {uid} の通がありません")))
    }

    /// **受信箱の通の数と、未読の数**（0.1.44）。件名も本文も取らない。
    ///
    /// つないで読めるかを、人が中身を見ずに確かめるための口（`warifu mail check`）。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]。
    pub async fn count(&mut self) -> Result<数, Error> {
        let 箱 = self.読むだけで開く("INBOX").await?;
        let 未読 = self
            .session
            .search("UNSEEN")
            .await
            .map_err(|e| Error::Imap(e.to_string()))?
            .len();
        Ok(数 {
            全部: 箱, 未読
        })
    }

    /// **受信箱を読むだけで開く**（`EXAMINE`）。返りは通の数。
    ///
    /// `SELECT` で開くと、サーバは「最近届いた」印を落とし、書ける形で開く。
    /// 割符は読むだけなので、**受信箱に何の跡も付けない**開き方にする（0.1.44）。
    async fn 読むだけで開く(&mut self, 箱: &str) -> Result<u32, Error> {
        self.session
            .examine(箱)
            .await
            .map(|箱| 箱.exists)
            .map_err(|e| Error::Imap(e.to_string()))
    }

    /// **送信済みの箱の名前を探す**（0.1.59）。`LIST "" "*"` の返りから、`\Sent` の印の付いた箱を選ぶ。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]。印の付いた箱が無いときも（サーバが RFC 6154 を話さない）、その旨を言う。
    pub async fn 送信済みの箱(&mut self) -> Result<String, Error> {
        use async_imap::types::NameAttribute;
        let mut 並び = Vec::new();
        {
            let mut 流れ = self
                .session
                .list(Some(""), Some("*"))
                .await
                .map_err(|e| Error::Imap(e.to_string()))?;
            while let Some(箱) = 流れ.next().await {
                let 箱 = 箱.map_err(|e| Error::Imap(e.to_string()))?;
                let 印 = 箱.attributes();
                並び.push((
                    箱.name().to_owned(),
                    印.iter().any(|a| matches!(a, NameAttribute::Sent)),
                    印.iter().any(|a| matches!(a, NameAttribute::NoSelect)),
                ));
            }
        }
        crate::convert::送信済みの箱を選ぶ(&並び).ok_or_else(|| {
            Error::Imap(format!(
                "送信済みの印（\\Sent）の付いた箱が見つかりません（箱は {} 個。このサーバは送信済みの印を出していません）",
                並び.len()
            ))
        })
    }

    /// **送信済みの一覧**（0.1.59）。新しいほうから `件数` 通の**ヘッダだけ**を返す（新しい順）。
    ///
    /// 箱は [`Mailbox::送信済みの箱`] で探し、`EXAMINE` で読むだけで開く。本文は取らない。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`] / [`Error::Unparsable`]。
    pub async fn 送信済みの一覧(
        &mut self,
        件数: usize,
    ) -> Result<Vec<送った見出し>, Error> {
        let 箱 = self.送信済みの箱().await?;
        let 全部 = self.読むだけで開く(&箱).await?;
        if 全部 == 0 || 件数 == 0 {
            return Ok(Vec::new());
        }
        let 件数 = u32::try_from(件数).unwrap_or(u32::MAX);
        let 先頭 = 全部.saturating_sub(件数) + 1;
        let mut 流れ = self
            .session
            .fetch(
                format!("{先頭}:{全部}"),
                "(UID INTERNALDATE BODY.PEEK[HEADER])",
            )
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        let mut 行 = Vec::new();
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            let (Some(uid), Some(ヘッダ)) = (一通.uid, 一通.header()) else {
                return Err(Error::Imap("UID かヘッダが返りませんでした".to_owned()));
            };
            let 時 = 一通.internal_date().map(|d| d.timestamp());
            行.push(送った見出しにする(uid, ヘッダ, 時)?);
        }
        行.reverse();
        Ok(行)
    }

    /// **送信済みの 1 通を開く**（0.1.59）。`BODY.PEEK[]` で取る。返りは人が読む形（[`Mailbox::開く`] と同じ）。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]（その UID が無いときも）/ [`Error::Unparsable`]。
    pub async fn 送信済みを開く(&mut self, uid: u32) -> Result<開いた通, Error> {
        let 箱 = self.送信済みの箱().await?;
        self.読むだけで開く(&箱).await?;
        let mut 流れ = self
            .session
            .uid_fetch(uid.to_string(), "BODY.PEEK[]")
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            if let Some(生) = 一通.body() {
                return 人が読む形にする(生);
            }
        }
        Err(Error::Imap(format!(
            "送信済みに UID {uid} の通がありません"
        )))
    }

    /// **Gmail か**（0.1.69）。`CAPABILITY` に `X-GM-EXT-1` があるか。繋ぎ先の名前では決めない。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]。
    pub async fn gmailか(&mut self) -> Result<bool, Error> {
        use async_imap::types::Capability;
        let 力 = self
            .session
            .capabilities()
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        Ok(力
            .iter()
            .any(|c| matches!(c, Capability::Atom(a) if a.eq_ignore_ascii_case("X-GM-EXT-1"))))
    }

    /// **箱を並べる**（0.1.69）。`LIST "" "*"` の返りを、名前と印にする。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]。
    pub async fn 箱を並べる(&mut self) -> Result<Vec<箱の名>, Error> {
        use async_imap::types::NameAttribute;
        let mut 並び = Vec::new();
        let mut 流れ = self
            .session
            .list(Some(""), Some("*"))
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        while let Some(箱) = 流れ.next().await {
            let 箱 = 箱.map_err(|e| Error::Imap(e.to_string()))?;
            let 印 = 箱
                .attributes()
                .iter()
                .filter_map(|a| match a {
                    NameAttribute::All => Some(箱の印::全部),
                    NameAttribute::Trash => Some(箱の印::ごみ箱),
                    NameAttribute::Junk => Some(箱の印::迷惑),
                    NameAttribute::Sent => Some(箱の印::送信済み),
                    NameAttribute::Drafts => Some(箱の印::下書き),
                    NameAttribute::Flagged => Some(箱の印::旗付き),
                    NameAttribute::NoSelect => Some(箱の印::開けない),
                    _ => None,
                })
                .collect();
            並び.push(箱の名 {
                名前: 箱.name().to_owned(),
                印,
            });
        }
        Ok(並び)
    }

    /// 選びから、開く箱と Gmail かを決める（受信箱だけのときは呼ばない）。
    async fn 選んだ箱(&mut self, 選び: &読む箱) -> Result<(bool, Vec<開く箱>), Error> {
        let gmail = self.gmailか().await?;
        let 並び = self.箱を並べる().await?;
        let 箱たち = 開く箱を決める(&並び, gmail, 選び).map_err(Error::Imap)?;
        Ok((gmail, 箱たち))
    }

    /// **選んだ箱から一覧を取る**（0.1.69）。ヘッダだけ・新しい順・既読にしない。
    ///
    /// 受信箱だけ（既定）なら [`Mailbox::一覧`] と同じ命令を送る（今までの口は今までと同じ）。
    /// そうでなければ箱ごとに新しいほうから `件数` 通を取り、Gmail は `X-GM-MSGID` で同じ通をまとめ、
    /// 箱をまたいで新しい順に並べて `件数` 通に切る。1 通ごとに、どの箱から読んだか（Gmail はラベル）を添える。
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]（名指しの箱が無いときも）/ [`Error::Unparsable`] / [`Error::NoSender`]。
    pub async fn 選んで一覧(
        &mut self,
        選び: &読む箱,
        件数: usize,
    ) -> Result<Vec<見出し>, Error> {
        if *選び == 読む箱::受信箱 {
            return self.一覧(件数).await;
        }
        let (gmail, 箱たち) = self.選んだ箱(選び).await?;
        let mut 行 = Vec::new();
        for 箱 in &箱たち {
            行.append(&mut self.一つの箱の見出し(箱, gmail, 件数).await?);
        }
        let mut 行 = 同じ通をまとめる(行, |h: &見出し| match h.所 {
            通の所::Gmail { msgid } => Some(msgid),
            _ => None,
        });
        行.sort_by_key(|h| std::cmp::Reverse(h.届いた));
        行.truncate(件数);
        Ok(行)
    }

    /// 1 つの箱から、新しいほうの `件数` 通の見出しを取る（Gmail のごみ箱・迷惑のラベルの通は除く）。
    async fn 一つの箱の見出し(
        &mut self,
        箱: &開く箱,
        gmail: bool,
        件数: usize,
    ) -> Result<Vec<見出し>, Error> {
        let (全部, uidvalidity) = self.読むだけで開いて印も(&箱.名前).await?;
        if 全部 == 0 || 件数 == 0 {
            return Ok(Vec::new());
        }
        let 件数 = u32::try_from(件数).unwrap_or(u32::MAX);
        let 先頭 = 全部.saturating_sub(件数) + 1;
        let 問い = if gmail {
            "(UID FLAGS INTERNALDATE X-GM-MSGID X-GM-LABELS BODY.PEEK[HEADER])"
        } else {
            "(UID FLAGS INTERNALDATE BODY.PEEK[HEADER])"
        };
        let mut 流れ = self
            .session
            .fetch(format!("{先頭}:{全部}"), 問い)
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        let mut 行 = Vec::new();
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            let (Some(uid), Some(ヘッダ)) = (一通.uid, 一通.header()) else {
                return Err(Error::Imap("UID かヘッダが返りませんでした".to_owned()));
            };
            let 既読 = 一通
                .flags()
                .any(|f| matches!(f, async_imap::types::Flag::Seen));
            let 届いた = 一通.internal_date().map(|d| d.timestamp());
            let (所, 在りか) = 所と在りか(&一通, 箱, gmail, uidvalidity, uid);
            if gmail && ごみか迷惑か(&在りか) {
                continue;
            }
            let mut h = 見出しにする(uid, ヘッダ, 届いた, 既読)?;
            h.所 = 所;
            h.在りか = 在りか;
            h.箱.clone_from(&箱.名前);
            行.push(h);
        }
        Ok(行)
    }

    /// **選んだ箱から、新しいほうの `件数` 通を本文ごと取る**（0.1.69・エージェントの `inbox_list`）。
    ///
    /// 受信箱だけ（既定）なら [`Mailbox::新しい順に取る`] と同じ。そうでなければ、まず箱ごとに
    /// 時刻と印だけを取って新しいほうの `件数` 通を決め（Gmail は `X-GM-MSGID` で同じ通をまとめる）、
    /// その通の本文だけを取る（箱が多くても、本文を取るのは `件数` 通まで）。既読にしない。
    ///
    /// # 失敗
    ///
    /// [`Mailbox::選んで一覧`] と同じ。
    pub async fn 選んで新しい順に取る(
        &mut self,
        選び: &読む箱,
        件数: usize,
        今: u64,
        受け手: Option<&str>,
    ) -> Result<Vec<Received>, Error> {
        if *選び == 読む箱::受信箱 {
            return self.新しい順に取る(件数, 今, 受け手).await;
        }
        let (gmail, 箱たち) = self.選んだ箱(選び).await?;
        let mut 候補たち = Vec::new();
        for (i, 箱) in 箱たち.iter().enumerate() {
            候補たち.append(&mut self.一つの箱の候補(i, 箱, gmail, 件数).await?);
        }
        let mut 候補たち = 同じ通をまとめる(候補たち, |c: &候補| c.msgid);
        候補たち.sort_by_key(|c| std::cmp::Reverse(c.届いた));
        候補たち.truncate(件数);

        let mut 通 = Vec::new();
        for (i, 箱) in 箱たち.iter().enumerate() {
            let この箱: Vec<&候補> = 候補たち.iter().filter(|c| c.箱 == i).collect();
            if この箱.is_empty() {
                continue;
            }
            self.読むだけで開く(&箱.名前).await?;
            通.append(&mut self.本文を取る(&この箱, 今, 受け手).await?);
        }
        通.sort_by_key(|r| std::cmp::Reverse(r.received_at()));
        Ok(通)
    }

    /// 開いた箱から、決めた通の本文を UID で取る。
    async fn 本文を取る(
        &mut self,
        この箱: &[&候補],
        今: u64,
        受け手: Option<&str>,
    ) -> Result<Vec<Received>, Error> {
        let mut uid: Vec<u32> = この箱.iter().map(|c| c.uid).collect();
        uid.sort_unstable();
        let 並び = uid.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        let mut 流れ = self
            .session
            .uid_fetch(並び, "BODY.PEEK[]")
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        let mut 通 = Vec::new();
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            let (Some(uid), Some(生)) = (一通.uid, 一通.body()) else {
                continue;
            };
            let Some(c) = この箱.iter().find(|c| c.uid == uid) else {
                continue;
            };
            let 時 = c.届いた.and_then(|t| u64::try_from(t).ok()).unwrap_or(今);
            通.push(仕分けて直す(生, 時, 受け手)?.with_在りか(c.在りか.clone()));
        }
        Ok(通)
    }

    /// 1 つの箱から、新しいほうの `件数` 通の時刻と印だけを取る（本文は取らない）。
    async fn 一つの箱の候補(
        &mut self,
        何番目: usize,
        箱: &開く箱,
        gmail: bool,
        件数: usize,
    ) -> Result<Vec<候補>, Error> {
        let (全部, uidvalidity) = self.読むだけで開いて印も(&箱.名前).await?;
        if 全部 == 0 || 件数 == 0 {
            return Ok(Vec::new());
        }
        let 件数 = u32::try_from(件数).unwrap_or(u32::MAX);
        let 先頭 = 全部.saturating_sub(件数) + 1;
        let 問い = if gmail {
            "(UID INTERNALDATE X-GM-MSGID X-GM-LABELS)"
        } else {
            "(UID INTERNALDATE)"
        };
        let mut 流れ = self
            .session
            .fetch(format!("{先頭}:{全部}"), 問い)
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        let mut 候補たち = Vec::new();
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            let Some(uid) = 一通.uid else {
                return Err(Error::Imap("UID が返りませんでした".to_owned()));
            };
            let (所, 在りか) = 所と在りか(&一通, 箱, gmail, uidvalidity, uid);
            if gmail && ごみか迷惑か(&在りか) {
                continue;
            }
            候補たち.push(候補 {
                箱: 何番目,
                uid,
                届いた: 一通.internal_date().map(|d| d.timestamp()),
                msgid: match 所 {
                    通の所::Gmail { msgid } => Some(msgid),
                    _ => None,
                },
                在りか,
            });
        }
        Ok(候補たち)
    }

    /// **1 通を、在り場所から開く**（0.1.69）。`BODY.PEEK[]` で取るので既読にしない。
    ///
    /// - 受信箱：[`Mailbox::開く`] と同じ
    /// - 名前の付いた箱：その箱を開き、`UIDVALIDITY` が一覧のときと違えば開かずに言う（箱が作り直されている）
    /// - Gmail：「すべてのメール」（`\All`）を開き、`X-GM-MSGID` で UID を探して開く
    ///
    /// # 失敗
    ///
    /// [`Error::Imap`]（その通が無いときも）/ [`Error::Unparsable`]。
    pub async fn 所で開く(&mut self, 所: &通の所) -> Result<開いた通, Error> {
        let uid = match 所 {
            通の所::受信箱 { uid } => return self.開く(*uid).await,
            通の所::箱 {
                箱,
                uidvalidity,
                uid,
            } => {
                let (_, 今の) = self.読むだけで開いて印も(箱).await?;
                if matches!((uidvalidity, 今の), (Some(前), Some(今)) if *前 != 今) {
                    return Err(Error::Imap(format!(
                        "箱「{}」が作り直されています（UIDVALIDITY が変わりました）。一覧を取り直してください",
                        修正utf7を解く(箱)
                    )));
                }
                *uid
            }
            通の所::Gmail { msgid } => self.gmailの通を探す(*msgid).await?,
        };
        let mut 流れ = self
            .session
            .uid_fetch(uid.to_string(), "BODY.PEEK[]")
            .await
            .map_err(|e| Error::Imap(e.to_string()))?;
        while let Some(一通) = 流れ.next().await {
            let 一通 = 一通.map_err(|e| Error::Imap(e.to_string()))?;
            if let Some(生) = 一通.body() {
                return 人が読む形にする(生);
            }
        }
        Err(Error::Imap(format!("UID {uid} の通がありません")))
    }

    /// 「すべてのメール」を開き、`X-GM-MSGID` の通の UID を探す。
    async fn gmailの通を探す(&mut self, msgid: u64) -> Result<u32, Error> {
        let 並び = self.箱を並べる().await?;
        let 全部 = 開く箱を決める(&並び, true, &読む箱::全部).map_err(Error::Imap)?;
        self.読むだけで開く(&全部[0].名前).await?;
        self.session
            .uid_search(format!("X-GM-MSGID {msgid}"))
            .await
            .map_err(|e| Error::Imap(e.to_string()))?
            .into_iter()
            .min()
            .ok_or_else(|| Error::Imap(format!("Gmail の通 {msgid} が見つかりません")))
    }

    /// 読むだけで開き、通の数と `UIDVALIDITY` を返す。
    async fn 読むだけで開いて印も(
        &mut self,
        箱: &str,
    ) -> Result<(u32, Option<u32>), Error> {
        self.session
            .examine(箱)
            .await
            .map(|箱| (箱.exists, 箱.uid_validity))
            .map_err(|e| Error::Imap(e.to_string()))
    }

    /// 閉じる。
    pub async fn logout(&mut self) -> Result<(), Error> {
        self.session
            .logout()
            .await
            .map_err(|e| Error::Imap(e.to_string()))
    }
}

/// 受信箱の数（[`Mailbox::count`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 数 {
    /// 受信箱の通の数。
    pub 全部: u32,
    /// そのうち未読。
    pub 未読: usize,
}

/// 本文を取る前の 1 通（どの箱の何番か・時刻・Gmail の印・在りか）。
struct 候補 {
    箱: usize,
    uid: u32,
    届いた: Option<i64>,
    msgid: Option<u64>,
    在りか: Vec<String>,
}

/// 取った 1 通の在り場所と、どの箱から読んだか。
///
/// Gmail は `X-GM-MSGID` を所にし、在りかは `X-GM-LABELS`（ラベルが 1 つも無い通は、読んだ箱の名）。
/// ほかのサーバは、箱の名前・`UIDVALIDITY`・UID を所にし、在りかは読んだ箱の名。
fn 所と在りか(
    一通: &async_imap::types::Fetch,
    箱: &開く箱,
    gmail: bool,
    uidvalidity: Option<u32>,
    uid: u32,
) -> (通の所, Vec<String>) {
    let 箱の所 = || 通の所::箱 {
        箱: 箱.名前.clone(),
        uidvalidity,
        uid,
    };
    if !gmail {
        return (箱の所(), vec![箱.見せる名.clone()]);
    }
    let ラベル: Vec<String> = 一通
        .gmail_labels()
        .map(|l| l.iter().map(|x| ラベルを読む(x)).collect())
        .unwrap_or_default();
    let 在りか = if ラベル.is_empty() {
        vec![箱.見せる名.clone()]
    } else {
        ラベル
    };
    let 所 = 一通
        .gmail_msg_id()
        .map_or_else(箱の所, |m| 通の所::Gmail { msgid: *m });
    (所, 在りか)
}

/// 文言に混ざった利用者名を伏せる。
///
/// 失敗の理由は残すが、**誰の資格情報かはログに残さない。**
fn 伏せる(文言: &str, 利用者: &str) -> String {
    文言.replace(利用者, "（伏せる）")
}
