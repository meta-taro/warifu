//! 行でやり取りする口。**送る側と受ける側で、同じ枠を使う。**

use std::io;

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

/// 1 行の上限（バイト）。
///
/// **本文の上限より少し大きいだけ。**JSON の飾りが乗る分しか足さない。
/// 上限を置かないと、改行を送らないだけで際限なく食わせられる。
const 行の上限: usize = crate::本文の上限 + 512;

/// **この機械からの返事の 1 行の上限**（バイト・0.1.38）。
///
/// 書き出し（`FromDesk::書き出し`）は控えた会話を 1 行にまとめて返す。17 行ほどで
/// [`行の上限`] を超え、受けた側が落として「この機械が返事をしません」になっていた（0.1.37）。
/// この機械は同じ利用者の手元のプロセスなので、大きめに取る。**上限そのものは残す**
/// （改行を送らないだけで際限なく食わせられないように）。この機械は返事をこれに収めて書く。
pub const 返事の上限: usize = 1024 * 1024;

/// **1 行を書き終えるまで待てる長さ**（0.1.63）。越えたら、相手は読んでいないとみなして口を切る。
pub const 書き込みの上限: std::time::Duration = std::time::Duration::from_secs(10);

/// 行で読み書きする口。
pub struct 口<S> {
    読み: BufReader<S>,
    /// **受けかけの行**（11-24）。[`口::受ける`] が取り消されても、読んだ分をここに残す。
    行: Vec<u8>,
    上限: usize,
    /// **書き込みが上限の時間を越えて切った**（0.1.63）。途中まで書いた行の続きを別の行で汚さないよう、
    /// 以後は書かず、受けるのも「閉じた」として返す（机の席の loop がそこで抜けて片付く）。
    切った: bool,
}

impl<S: AsyncRead + AsyncWrite + Unpin> 口<S> {
    /// 繋がった 1 本を、行の口にする。**エージェントから受ける側**（この機械）はこれ。
    pub fn 新しく(下: S) -> Self {
        Self {
            読み: BufReader::new(下),
            行: Vec::new(),
            上限: 行の上限,
            切った: false,
        }
    }

    /// **この機械からの返事を受ける側**（MCP・CLI）。1 行の上限は [`返事の上限`]。
    pub fn 返事用(下: S) -> Self {
        Self {
            上限: 返事の上限,
            ..Self::新しく(下)
        }
    }

    /// 1 行送る。**行末は必ずここで付ける。**
    ///
    /// **[`書き込みの上限`] を越えたら諦めて口を切る**（0.1.63）。相手が読まなくなると、
    /// 書き込みはそこで止まり続け、口の頼みにも答えられず、相手が閉じても気づかなかった。
    /// 切ったあとの `送る` は失敗を返し、`受ける` は `None`（閉じた）を返す。
    pub async fn 送る(&mut self, 中身: &str) -> io::Result<()> {
        if self.切った {
            return Err(切った訳());
        }
        let 下 = self.読み.get_mut();
        let 書く = async {
            下.write_all(中身.as_bytes()).await?;
            下.write_all(b"\n").await?;
            下.flush().await
        };
        match tokio::time::timeout(書き込みの上限, 書く).await {
            Ok(結果) => 結果,
            Err(_) => {
                self.切った = true;
                Err(切った訳())
            }
        }
    }

    /// **書き込みが上限の時間を越えて、この口を切ったか**（0.1.63）。記録に訳を書くため。
    #[must_use]
    pub const fn 切ったか(&self) -> bool {
        self.切った
    }

    /// 1 行受ける。相手が閉じたら `None`。
    ///
    /// **長すぎる行は、切り詰めずに落とす。**切り詰めると
    /// 「途中まで通った」形になり、読み手が半端な JSON を見る。
    ///
    /// **取り消しても崩れない**（11-24）。画面の机は「エージェントから来る行」と「配るもの」を
    /// `select!` で同時に待つ。読みかけの分は [`口::行`] に残り、次に呼んだときに続きから読む
    /// （頭で捨てると、行の後半だけを JSON として読んで線を切っていた）。
    pub async fn 受ける(&mut self) -> io::Result<Option<String>> {
        if self.切った {
            return Ok(None);
        }
        let 残り = (self.上限 + 1).saturating_sub(self.行.len());
        let mut 枠 = (&mut self.読み).take(残り as u64);
        let 読んだ = 枠.read_until(b'\n', &mut self.行).await?;
        if 読んだ == 0 && self.行.is_empty() {
            return Ok(None);
        }
        let 行 = std::mem::take(&mut self.行);
        if 行.len() > self.上限 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "行が長すぎます"));
        }
        let 行 = String::from_utf8(行)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "行が UTF-8 ではありません"))?;
        Ok(Some(行.trim_end().to_owned()))
    }
}

fn 切った訳() -> io::Error {
    io::Error::new(
        io::ErrorKind::TimedOut,
        format!(
            "相手が {} 秒読まなかったので、口を切りました",
            書き込みの上限.as_secs()
        ),
    )
}

#[cfg(test)]
mod 試験 {
    use super::*;

    async fn 一行を流す(長さ: usize, 大きく: bool) -> io::Result<Option<String>> {
        let (送り, 受け) = tokio::io::duplex(長さ + 16);
        let mut 送る口 = 口::新しく(送り);
        let mut 受ける口 = if 大きく {
            口::返事用(受け)
        } else {
            口::新しく(受け)
        };
        let 行 = "あ".repeat(長さ / 3);
        let 書く = tokio::spawn(async move { 送る口.送る(&行).await });
        let 読んだ = 受ける口.受ける().await;
        let _ = 書く.await;
        読んだ
    }

    #[tokio::test]
    async fn エージェントから来る行は_本文の上限を少し超えたら落とす() {
        assert!(一行を流す(行の上限 + 300, false).await.is_err());
    }

    #[tokio::test]
    async fn この機械からの返事は_長い書き出しでも受ける() {
        // 0.1.37 まで、17 行ほどの会話を書き出すと 1 行が上限を超え、
        // MCP が返事を落として「この機械が返事をしません」になっていた
        let 読んだ = 一行を流す(64 * 1024, true).await.unwrap().unwrap();
        assert!(読んだ.len() > 行の上限);
    }

    #[tokio::test]
    async fn この機械からの返事にも_上限はある() {
        assert!(一行を流す(返事の上限 + 300, true).await.is_err());
    }

    /// **読まない相手へ書くと、上限の時間で諦めて切る**（0.1.63）。
    ///
    /// 0.1.62 まで、口の側（MCP）が読まなくなると、この機械の書き込みがそこで止まり続け、
    /// その口の頼みに一切答えず、相手が閉じても気づかず片付かなかった（11-28）。
    #[tokio::test(start_paused = true)]
    async fn 読まない相手へ書いたら_上限の時間で諦めて切る() {
        let (送り, _読まない) = tokio::io::duplex(64);
        let mut 送る口 = 口::新しく(送り);
        let 行 = "あ".repeat(100);
        let 始め = tokio::time::Instant::now();
        let 結果 = 送る口.送る(&行).await;
        let 待った = 始め.elapsed();
        assert_eq!(
            結果.expect_err("読まない相手へ書けてしまった").kind(),
            io::ErrorKind::TimedOut
        );
        assert!(待った >= 書き込みの上限 && 待った < 書き込みの上限 * 2);
        // **切った口は、もう書かない・受けない**（途中まで書いた行の続きを、別の行で汚さない）
        assert!(送る口.送る("{}").await.is_err());
        assert!(matches!(送る口.受ける().await, Ok(None)));
    }

    #[tokio::test(start_paused = true)]
    async fn 読む相手へは_遅くても上限の内に読めば切らない() {
        let (送り, 受け) = tokio::io::duplex(64);
        let mut 送る口 = 口::新しく(送り);
        let mut 受ける口 = 口::返事用(受け);
        let 行 = "あ".repeat(300);
        let 期待 = 行.clone();
        let 書く = tokio::spawn(async move { 送る口.送る(&行).await });
        // 受け手は遅いが、上限の内に読む
        tokio::time::sleep(書き込みの上限 / 2).await;
        let 読んだ = 受ける口.受ける().await.unwrap();
        assert_eq!(読んだ.as_deref(), Some(期待.as_str()));
        assert!(書く.await.unwrap().is_ok());
    }

    #[tokio::test]
    async fn 受けている途中で取り消されても_行は崩れない() {
        let (mut 送り, 受け) = tokio::io::duplex(64);
        let mut 受ける口 = 口::新しく(受け);
        送り
            .write_all("{\"型\":\"顔\",\"欠".as_bytes())
            .await
            .unwrap();
        送り.flush().await.unwrap();
        // 行の前半だけが届いた所で、受けるのを取り消す（select! で別の枝が先に来た形）
        tokio::select! {
            _ = 受ける口.受ける() => panic!("改行の前に返った"),
            () = tokio::time::sleep(std::time::Duration::from_millis(20)) => {}
        }
        送り
            .write_all("片\":\"あいう\"}\n".as_bytes())
            .await
            .unwrap();
        送り.flush().await.unwrap();
        let 行 = 受ける口.受ける().await.unwrap();
        assert_eq!(行.as_deref(), Some("{\"型\":\"顔\",\"欠片\":\"あいう\"}"));
    }
}
