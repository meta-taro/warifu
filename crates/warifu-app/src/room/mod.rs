//! **ルームの手順を、経路も画面も知らない形で持つ**（0.1.40・計画 1-A）。
//!
//! 画面（Tauri）の受信の本体は 500 行を超え、名簿・主催・線の状態を 5 つの錠に分けて持ち、
//! **直接の試験が 1 本も無かった。**机上の網（`room_sim`）はその手順を手で写していて、
//! 写しがずれても気づけなかった（0.1.39 の名簿の直しが、受け取る側で死んでいた）。
//!
//! ここでは **「何が起きたか」を受けて「何をするか」を返す**だけにする。
//!
//! ```text
//!   入り口（届いた・線がついた・線が切れた・建てた・入った・畳む・言う）
//!      │
//!      ▼  受ける(&mut self, 入り口) -> Vec<手配>
//!   手配（送る・画面へ・文字が届いた・食い違い・捨てた …）
//! ```
//!
//! 送るのも画面へ出すのも**皮**（Tauri の受信の輪・試験の網）がやる。
//! ここは状態と規則だけなので、**机上の網も、同一プロセスの 3 結び目の試験も、同じ本物を動かせる。**
//!
//! **決まり**（手で写していた所で、ずれていた所をここで 1 つにする）：
//! - 主催かは**覚えた主催が自分か**で決める（覚えていないルームは自分が建てたもの）。名簿の並びでは決めない
//! - 配るのは**その部屋の、線のある相手だけ**。ほかの部屋の線には配らない
//! - 主催は、名簿が動いたら（入った・抜けた・線が切れて外した）名簿を配る
//! - `届いた` に対して空を返さない。状態が動くか、`捨てた` を返す（**黙って捨てない**）

use std::collections::HashMap;

use warifu_core::PublicKey;
use warifu_meeting::{MeetingId, Notice, Roster};

use crate::{Conference, DEFAULT_CAPACITY, Error, Event};

/// 起きたこと。皮がこれを作って `受ける` に渡す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 入り口 {
    /// 線の向こうから知らせが届いた。
    届いた {
        線の相手: PublicKey, 知らせ: Notice
    },
    /// 線がついた（叩かれた・呼びに行って繋がった）。
    線がついた { 相手: PublicKey },
    /// 線が切れた。
    線が切れた { 相手: PublicKey },
    /// 自分で部屋を建てた。`id` が無ければ新しく作る。
    建てた {
        id: Option<MeetingId>, 定員: usize
    },
    /// 招かれて部屋に入った。名簿は主催がくれたもの（自分を先頭に組み直す）。
    入った {
        部屋: MeetingId,
        主催: PublicKey,
        名簿: Vec<PublicKey>,
        定員: usize,
        見る: bool,
    },
    /// 部屋を畳む（抜ける）。
    畳む { 部屋: MeetingId },
    /// この機械が文字を言った。
    言う {
        部屋: MeetingId,
        本文: String,
        話し手: Option<String>,
    },
    /// 人が見る部屋を変えた（持っている部屋だけ）。
    見る { 部屋: MeetingId },
}

/// 捨てた訳。**記録に残すためのもの**で、相手には返さない（D31）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 捨てた訳 {
    知らないルーム,
    差出人が線の相手と違う,
    主催でない相手からの名簿,
    名簿に居ない相手からの下ごしらえ,
    主催への線が無い,
    名簿が受け取らなかった,
    /// もう名簿に居ない相手の退出（線が切れた時点で外している・D83）。
    もう居ない相手の退出,
    /// 自分が主催していない部屋への「ここまで持っている」。
    主催でない部屋への追いつき,
    /// 印の無い「ここまで持っている」。何を持っているか分からないので送り直さない。
    印の無い追いつき,
    /// その部屋に居たことの無い相手の「ここまで持っている」。
    居たことの無い相手の追いつき,
    /// 印が控えに無い（主催が上がり直した・控えより古い）。預かり分だけを渡す。
    控えに無い印,
    /// 持っていない分は無かった。
    追いつく分が無い,
    /// 主催でない相手からの「抜けた分を何件渡したか」。
    主催でない相手からの追いついた,
}

/// やること。皮が順に果たす。**順序に意味がある**（画面へ出してから配る、など）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 手配 {
    /// その相手の線へ知らせを送る。線が無ければ皮が記録して落とす。
    送る {
        宛先: PublicKey, 知らせ: Notice
    },
    /// 画面へ出来事を渡す。
    画面へ { 部屋: MeetingId, 出来事: Event },
    /// 名簿に居る相手が入り直した。画面は通話を作り直す。
    画面へ入り直し {
        部屋: MeetingId, 相手: PublicKey
    },
    /// 文字が届いた。
    文字が届いた {
        部屋: MeetingId,
        差出人: PublicKey,
        話し手: Option<String>,
        本文: String,
    },
    /// 画像が届いた。絵はエージェントに渡さない（皮が札にする）。
    画像が届いた {
        部屋: MeetingId,
        差出人: PublicKey,
        話し手: Option<String>,
        型: String,
        中身: Vec<u8>,
    },
    /// 主催が「居る」と言った相手を、戸口で通す。
    戸口で迎える { 相手: PublicKey },
    /// 線が切れた相手を名簿に残したまま、画面へ「切れた」と言う。
    閉じた { 相手: PublicKey, 居た: bool },
    /// 画面と本体、または名簿と届いたものが食い違った。机へ 1 行・記録へ。
    食い違い { 文: String },
    /// その部屋で最後に持っている文字の印。皮がファイルに置き、上がり直したら `印を思い出す` で戻す。
    印を覚える { 部屋: MeetingId, 印: [u8; 32] },
    /// 捨てた。記録へ。
    捨てた {
        知らせ: &'static str, 訳: 捨てた訳
    },
    /// **主催から、抜けた分を何件取り戻したか**（0.1.60）。皮が人とエージェントに言う。
    取り戻した {
        部屋: MeetingId,
        件数: u32,
        取り戻せない: bool,
    },
    /// この層では扱わない知らせ（名乗り・紹介・鍵・部屋の名前・合言葉・回線）。皮がいままでどおり扱う。
    皮に任せる {
        線の相手: PublicKey, 知らせ: Notice
    },
}

/// この機械のルームの状態。**経路も画面も持たない。**
#[derive(Debug, Clone)]
pub struct 部屋たち {
    me: PublicKey,
    棚: HashMap<MeetingId, Conference>,
    /// 部屋ごとの主催。**自分が建てた部屋は載せない**（載せないことが「自分が主催」の印）。
    主催たち: HashMap<MeetingId, PublicKey>,
    見ている: Option<MeetingId>,
    /// 線のある相手。
    線たち: Vec<PublicKey>,
    /// **主催が預かっている文字**（Issue #1・0.1.42）。部屋ごと・相手ごと。
    ///
    /// 線が切れた（抜けたのではない）相手あての発言を、主催が預かり、その相手が入り直したら渡す。
    /// 自分で抜けた相手・部屋を畳んだら捨てる。相手ごとに [`預かる上限`] 件まで（古い分から落とす）。
    預かり: HashMap<(MeetingId, PublicKey), std::collections::VecDeque<Notice>>,
    /// **部屋ごとの直近の文字**（0.1.42）。番・印・知らせ。[`控える上限`] 件まで。
    控え: HashMap<MeetingId, std::collections::VecDeque<(u64, [u8; 32], Notice)>>,
    /// 控えの次の番。
    次の番: u64,
    /// 主催が、相手が部屋に入ったときの番を覚える。**これより前の文字は送り直さない。**
    入った番: HashMap<(MeetingId, PublicKey), u64>,
    /// 部屋ごとの、最後に持っている文字の印（上がり直しても皮が戻す）。
    最後の印: HashMap<MeetingId, [u8; 32]>,
    /// **名簿に居ない相手へ「居ない」と告げた時刻と回数**（0.1.48）。入り直したら消す。
    居ないと告げた: HashMap<(MeetingId, PublicKey), (std::time::Instant, u8)>,
}

/// 「居ない」を告げ直すまでの間。届いた様子が無ければ、もう 1 度だけ告げる（0.1.48）。
pub const 告げ直すまで: std::time::Duration = std::time::Duration::from_secs(60);

/// **名簿に居ない相手へ「居ない」と告げるか**（0.1.48）。初めてなら告げる。
/// 告げてから [`告げ直すまで`] たっても入り直さなければ、もう 1 度だけ告げる（送りっぱなしの 1 度にしない）。
#[must_use]
pub fn 居ないと告げるか(
    前: Option<(std::time::Instant, u8)>,
    今: std::time::Instant,
) -> bool {
    match 前 {
        None => true,
        Some((時, 回)) => 回 < 2 && 今.saturating_duration_since(時) >= 告げ直すまで,
    }
}

/// 部屋ごとに控える文字の上限（件）。
pub const 控える上限: usize = 200;

/// 1 人ぶんに預かる上限（件）。超えたら古い分から落とす。
pub const 預かる上限: usize = 200;

impl 部屋たち {
    #[must_use]
    pub fn new(me: PublicKey) -> Self {
        Self {
            me,
            棚: HashMap::new(),
            主催たち: HashMap::new(),
            見ている: None,
            線たち: Vec::new(),
            預かり: HashMap::new(),
            控え: HashMap::new(),
            次の番: 0,
            入った番: HashMap::new(),
            最後の印: HashMap::new(),
            居ないと告げた: HashMap::new(),
        }
    }

    /// その部屋で最後に持っている文字の印。
    #[must_use]
    pub fn 最後の印(&self, 部屋: MeetingId) -> Option<[u8; 32]> {
        self.最後の印.get(&部屋).copied()
    }

    /// 上がり直したとき、皮が覚えておいた印を戻す（部屋に入る前でよい）。
    pub fn 印を思い出す(&mut self, 部屋: MeetingId, 印: [u8; 32]) {
        self.最後の印.insert(部屋, 印);
    }

    /// **ディスクに残した会話を、その部屋の控えへ戻す**（0.1.60）。主催が立ち上げ直したあと、皮が 1 度だけ呼ぶ。
    ///
    /// 控えはメモリーだけにあったので、主催が立ち上げ直すと、留守だった客が戻っても
    /// 抜けた分を渡せなかった。古い順に渡すこと。文字でないものは飛ばす。
    /// 戻した分の印は「最後に持っている印」にしない（それは皮がファイルから戻す）。
    pub fn 会話を戻す(&mut self, 部屋: MeetingId, 古い順: Vec<Notice>) {
        let mut 戻した: std::collections::VecDeque<([u8; 32], Notice)> = 古い順
            .into_iter()
            .filter_map(|知らせ| Some((知らせ.文字の印()?, 知らせ)))
            .collect();
        // 立ち上げ直したあとに届いて控えた分は、戻した分の後ろに置く（同じ印は 1 つだけ）
        let 箱 = self.控え.entry(部屋).or_default();
        for (_, 印, 知らせ) in 箱.drain(..) {
            if !戻した.iter().any(|(h, _)| *h == 印) {
                戻した.push_back((印, 知らせ));
            }
        }
        while 戻した.len() > 控える上限 {
            戻した.pop_front();
        }
        // 番は並びの順に、いまより大きい番から振り直す
        for (印, 知らせ) in 戻した {
            箱.push_back((self.次の番, 印, 知らせ));
            self.次の番 += 1;
        }
    }

    /// 文字を控え、その印を覚える。文字でなければ何もしない。
    fn 控える(&mut self, 部屋: MeetingId, 知らせ: &Notice) -> Option<手配> {
        let 印 = 知らせ.文字の印()?;
        let 箱 = self.控え.entry(部屋).or_default();
        箱.push_back((self.次の番, 印, 知らせ.clone()));
        self.次の番 += 1;
        while 箱.len() > 控える上限 {
            箱.pop_front();
        }
        self.最後の印.insert(部屋, 印);
        Some(手配::印を覚える { 部屋, 印 })
    }

    /// **入り直した客へ、持っていない分を送り直す**（0.1.42）。
    ///
    /// 印より後で、その客が部屋に入った後の文字だけ。その客自身の文字は送らない。
    /// 送り直したら預かりは消す（同じ分が Join でもう一度渡らないように）。
    fn 追いつかせる(
        &mut self,
        相手: PublicKey,
        部屋: MeetingId,
        最後: Option<[u8; 32]>,
    ) -> Vec<手配> {
        let 捨てる = |訳| {
            vec![手配::捨てた {
                知らせ: "追いつき",
                訳,
            }]
        };
        if !self.主催か(部屋) {
            return 捨てる(捨てた訳::主催でない部屋への追いつき);
        }
        let Some(印) = 最後 else {
            return 捨てる(捨てた訳::印の無い追いつき);
        };
        let 箱 = self.控え.get(&部屋);
        let Some(どこ) = 箱.and_then(|b| b.iter().rposition(|(_, h, _)| *h == 印)) else {
            // **主催も持っていない**（控えより古い・主催が交代した）。渡せなかったと客へ言う（0.1.60）。
            // 預かりは入り直し（Join）で渡る
            let mut 出 = 捨てる(捨てた訳::控えに無い印);
            出.push(手配::送る {
                宛先: 相手,
                知らせ: Notice::追いついた {
                    meeting: 部屋,
                    件数: 0,
                    取り戻せない: true,
                },
            });
            return 出;
        };
        // **入った番が分からない（主催が立ち上げ直した）なら、印の所に居たとみる**（0.1.60）。
        // 客がその印を持っているのは、その発言のときに部屋に居たから
        let 入り = self.入った番.get(&(部屋, 相手)).copied().unwrap_or(0);
        let 送る: Vec<手配> = 箱
            .into_iter()
            .flatten()
            .skip(どこ + 1)
            .filter(|(番, _, 知らせ)| {
                *番 >= 入り && !matches!(知らせ, Notice::Text { from, .. } if *from == 相手)
            })
            .map(|(_, _, 知らせ)| 手配::送る {
                宛先: 相手,
                知らせ: 知らせ.clone(),
            })
            .collect();
        // **預かった分のうち、控えから送り直さない分も渡す**（0.1.48）。
        // 名簿から外れている間に客が自分で話すと、客の最後の印はその発言になる。印より前に預かった分は
        // 控えの「印のあと」に入らず、預かりも捨てていたので、ずれていた間の発言が届かなかった（11-10）
        let 預け: Vec<手配> = self
            .預かり
            .remove(&(部屋, 相手))
            .unwrap_or_default()
            .into_iter()
            .filter(|n| {
                !送る
                    .iter()
                    .any(|h| matches!(h, 手配::送る { 知らせ, .. } if 知らせ == n))
            })
            .map(|知らせ| 手配::送る {
                宛先: 相手, 知らせ
            })
            .collect();
        let mut 送る: Vec<手配> = 預け.into_iter().chain(送る).collect();
        if 送る.is_empty() {
            return 捨てる(捨てた訳::追いつく分が無い);
        }
        // **何件渡したかを、送り直した後に言う**（0.1.60）
        let 件数 = u32::try_from(送る.len()).unwrap_or(u32::MAX);
        送る.push(手配::送る {
            宛先: 相手,
            知らせ: Notice::追いついた {
                meeting: 部屋,
                件数,
                取り戻せない: false,
            },
        });
        送る
    }

    /// その部屋で預かっている件数（全員ぶん）。
    #[must_use]
    pub fn 預かっている数(&self, 部屋: MeetingId) -> usize {
        self.預かり
            .iter()
            .filter(|((r, _), _)| *r == 部屋)
            .map(|(_, v)| v.len())
            .sum()
    }

    /// その部屋で、**主催が留守として預かっている相手**（0.1.42）。
    ///
    /// 線が切れた相手は名簿から外れる（D83）ので、名簿だけを見ると「渡せていない相手」が見えない。
    /// 入り直して預かり分を渡すか、自分で抜けるか、部屋を畳むと消える
    #[must_use]
    pub fn 留守の相手(&self, 部屋: MeetingId) -> Vec<PublicKey> {
        let mut 相手: Vec<PublicKey> = self
            .預かり
            .keys()
            .filter(|(r, _)| *r == 部屋)
            .map(|(_, k)| *k)
            .collect();
        相手.sort_by_key(|k| k.to_bytes());
        相手
    }

    /// 主催が、線の切れた（留守の）面々あての知らせを預かる。差出人・線のある相手には預けない。
    fn 留守の分を預かる(
        &mut self, 部屋: MeetingId, 差出人: PublicKey, 知らせ: &Notice
    ) {
        let 留守: Vec<PublicKey> = self
            .預かり
            .keys()
            .filter(|(r, k)| *r == 部屋 && *k != 差出人 && !self.線たち.contains(k))
            .map(|(_, k)| *k)
            .collect();
        for k in 留守 {
            if let Some(箱) = self.預かり.get_mut(&(部屋, k)) {
                箱.push_back(知らせ.clone());
                while 箱.len() > 預かる上限 {
                    箱.pop_front();
                }
            }
        }
    }

    /// 入り直した相手へ、預かった分を順に渡す。渡したら消す。
    fn 預かりを渡す(&mut self, 部屋: MeetingId, 相手: PublicKey) -> Vec<手配> {
        self.預かり
            .remove(&(部屋, 相手))
            .unwrap_or_default()
            .into_iter()
            .map(|知らせ| 手配::送る {
                宛先: 相手, 知らせ
            })
            .collect()
    }

    #[must_use]
    pub fn me(&self) -> PublicKey {
        self.me
    }

    #[must_use]
    pub fn 棚(&self) -> &HashMap<MeetingId, Conference> {
        &self.棚
    }

    #[must_use]
    pub fn 見ている(&self) -> Option<MeetingId> {
        self.見ている
    }

    #[must_use]
    pub fn 主催(&self, 部屋: MeetingId) -> Option<PublicKey> {
        self.主催たち.get(&部屋).copied()
    }

    /// **その部屋の主催は自分か。**覚えていない部屋は自分が建てたもの。名簿の並びでは決めない。
    #[must_use]
    pub fn 主催か(&self, 部屋: MeetingId) -> bool {
        self.主催たち.get(&部屋).is_none_or(|h| *h == self.me)
    }

    #[must_use]
    pub fn 線があるか(&self, 相手: PublicKey) -> bool {
        self.線たち.contains(&相手)
    }

    /// その部屋の、**線のある**自分以外の面々。配る先はこれだけ。
    #[must_use]
    pub fn 線のある面々(&self, 部屋: MeetingId) -> Vec<PublicKey> {
        self.棚
            .get(&部屋)
            .map(|c| {
                c.members()
                    .iter()
                    .copied()
                    .filter(|k| *k != self.me && self.線があるか(*k))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 起きたことを受けて、やることを返す。
    pub fn 受ける(&mut self, 入り: 入り口) -> Vec<手配> {
        match 入り {
            入り口::届いた {
                線の相手, 知らせ
            } => self.届いた(線の相手, 知らせ),
            入り口::線がついた { 相手 } => {
                if !self.線たち.contains(&相手) {
                    self.線たち.push(相手);
                }
                Vec::new()
            }
            入り口::線が切れた { 相手 } => self.線が切れた(相手),
            入り口::建てた { id, 定員 } => self.建てた(id, 定員),
            入り口::入った {
                部屋,
                主催,
                名簿,
                定員,
                見る,
            } => self.入った(部屋, 主催, &名簿, 定員, 見る),
            入り口::畳む { 部屋 } => self.畳む(部屋),
            入り口::言う {
                部屋, 本文, 話し手
            } => self.言う(部屋, 本文, 話し手),
            入り口::見る { 部屋 } => {
                if !self.棚.contains_key(&部屋) {
                    return vec![手配::捨てた {
                        知らせ: "見る",
                        訳: 捨てた訳::知らないルーム,
                    }];
                }
                self.見ている = Some(部屋);
                Vec::new()
            }
        }
    }

    fn 建てた(&mut self, id: Option<MeetingId>, 定員: usize) -> Vec<手配> {
        let 定員 = if 定員 == 0 {
            DEFAULT_CAPACITY
        } else {
            定員
        };
        let c = match id {
            Some(id) => Conference::host_with_id(self.me, 定員, id),
            None => Conference::host(self.me, 定員),
        };
        let Ok(c) = c else {
            return vec![手配::捨てた {
                知らせ: "建てた",
                訳: 捨てた訳::名簿が受け取らなかった,
            }];
        };
        let id = c.id();
        self.棚.insert(id, c);
        self.主催たち.remove(&id);
        self.見ている.get_or_insert(id);
        Vec::new()
    }

    /// 招かれて入る。**名簿は自分を先頭に組み直す**（先頭は外せないので、主催が消えなくなる）。
    fn 入った(
        &mut self,
        部屋: MeetingId,
        主催: PublicKey,
        名簿: &[PublicKey],
        定員: usize,
        見る: bool,
    ) -> Vec<手配> {
        let 定員 = if 定員 == 0 {
            DEFAULT_CAPACITY
        } else {
            定員
        };
        let Ok(mut r) = Roster::with_capacity(self.me, 定員) else {
            return vec![手配::捨てた {
                知らせ: "入った",
                訳: 捨てた訳::名簿が受け取らなかった,
            }];
        };
        let _ = r.add(主催);
        for k in 名簿 {
            if *k != self.me && *k != 主催 {
                // 満員で足せない分は落とす（定員は主催が決めた）
                let _ = r.add(*k);
            }
        }
        self.棚.insert(部屋, Conference::joined(self.me, 部屋, r));
        self.主催たち.insert(部屋, 主催);
        if 見る {
            self.見ている = Some(部屋);
        } else {
            self.見ている.get_or_insert(部屋);
        }
        // **持っている所を先に言う**（0.1.42）。主催は Join の前にこれを受け、持っていない分を送り直す
        vec![
            手配::送る {
                宛先: 主催,
                知らせ: Notice::Since {
                    meeting: 部屋,
                    最後: self.最後の印.get(&部屋).copied(),
                },
            },
            手配::送る {
                宛先: 主催,
                知らせ: Notice::Join { meeting: 部屋 },
            },
        ]
    }

    fn 畳む(&mut self, 部屋: MeetingId) -> Vec<手配> {
        let mut 出 = Vec::new();
        for k in self.線のある面々(部屋) {
            出.push(手配::送る {
                宛先: k,
                知らせ: Notice::Leave { meeting: 部屋 },
            });
        }
        self.棚.remove(&部屋);
        self.主催たち.remove(&部屋);
        self.預かり.retain(|(r, _), _| *r != 部屋);
        self.入った番.retain(|(r, _), _| *r != 部屋);
        self.控え.remove(&部屋);
        self.最後の印.remove(&部屋);
        if self.見ている == Some(部屋) {
            self.見ている = self.棚.keys().next().copied();
        }
        出
    }

    /// 言う。**ゲストは主催へだけ、主催は面々へ。**主催が配るので、ほかの全員に 1 回ずつ届く。
    fn 言う(
        &mut self, 部屋: MeetingId, 本文: String, 話し手: Option<String>
    ) -> Vec<手配> {
        if !self.棚.contains_key(&部屋) {
            return vec![手配::捨てた {
                知らせ: "言う",
                訳: 捨てた訳::知らないルーム,
            }];
        }
        let 知らせ = Notice::Text {
            meeting: 部屋,
            from: self.me,
            話し手,
            body: 本文,
        };
        if self.主催か(部屋) {
            let me = self.me;
            self.留守の分を預かる(部屋, me, &知らせ);
            let mut 出: Vec<手配> = self.控える(部屋, &知らせ).into_iter().collect();
            出.extend(self.線のある面々(部屋).into_iter().map(|k| 手配::送る {
                宛先: k,
                知らせ: 知らせ.clone(),
            }));
            return 出;
        }
        match self.主催(部屋) {
            Some(h) if self.線があるか(h) => {
                let mut 出: Vec<手配> = self.控える(部屋, &知らせ).into_iter().collect();
                出.push(手配::送る {
                    宛先: h, 知らせ
                });
                出
            }
            _ => vec![手配::捨てた {
                知らせ: "言う",
                訳: 捨てた訳::主催への線が無い,
            }],
        }
    }

    fn 線が切れた(&mut self, 相手: PublicKey) -> Vec<手配> {
        self.線たち.retain(|k| *k != 相手);
        let mut 出 = Vec::new();
        let mut 居た = false;
        let 部屋たち: Vec<MeetingId> = self.棚.keys().copied().collect();
        for 部屋 in 部屋たち {
            let 主催か = self.主催か(部屋);
            let Some(c) = self.棚.get_mut(&部屋) else {
                continue;
            };
            // **経路が落ちたら、その人は名簿にも居ない**（D83・本体の `汲む` と同じ）。
            // 外さないと、同じ相手が入り直しても Join が冪等で何も起きない。
            // 主催はさらに、外した名簿を配り直す（残りの客の名簿を揃える）
            if !c.members().contains(&相手) {
                continue;
            }
            居た = true;
            if !主催か {
                let _ = c.on_notice(相手, &Notice::Leave { meeting: 部屋 });
                continue;
            }
            {
                // **切れた相手は留守として預かり始める**（Issue #1）。抜けたのではないので、戻ったら渡す
                self.預かり.entry((部屋, 相手)).or_default();
                let events = c
                    .on_notice(相手, &Notice::Leave { meeting: 部屋 })
                    .unwrap_or_default();
                if roster::名簿を配るか(true, &events) {
                    出.extend(self.名簿を配る(部屋, Some(相手)));
                }
            }
        }
        出.push(手配::閉じた { 相手, 居た });
        出
    }

    /// 主催の名簿の写し（先頭が主催）。
    fn 名簿の写し(&self, 部屋: MeetingId) -> Option<Roster> {
        let c = self.棚.get(&部屋)?;
        let mut r = Roster::with_capacity(self.me, c.capacity()).ok()?;
        for k in c.members() {
            if *k != self.me {
                let _ = r.add(*k);
            }
        }
        Some(r)
    }

    /// 主催が、いまの名簿を線のある面々へ配る。`除く` は入った本人（本人へは
    /// [`roster::入った本人へ名簿を渡すか`] で別に、先に渡す）。
    fn 名簿を配る(&self, 部屋: MeetingId, 除く: Option<PublicKey>) -> Vec<手配> {
        let Some(r) = self.名簿の写し(部屋) else {
            return Vec::new();
        };
        self.線のある面々(部屋)
            .into_iter()
            .filter(|k| Some(*k) != 除く)
            .map(|k| 手配::送る {
                宛先: k,
                知らせ: Notice::Invite {
                    meeting: 部屋,
                    roster: r.clone(),
                },
            })
            .collect()
    }

    fn 届いた(&mut self, 線の相手: PublicKey, 知らせ: Notice) -> Vec<手配> {
        let 部屋 = 知らせ.meeting();
        if !self.棚.contains_key(&部屋) {
            return vec![手配::捨てた {
                知らせ: 知らせの名(&知らせ),
                訳: 捨てた訳::知らないルーム,
            }];
        }
        match 知らせ {
            Notice::Invite { meeting, roster } => self.名簿が来た(線の相手, meeting, &roster),
            Notice::Text {
                meeting,
                from,
                話し手,
                body,
            } => self.配られたものが来た(
                線の相手,
                meeting,
                from,
                配られたもの::文字 {
                    話し手, 本文: body
                },
            ),
            Notice::Image {
                meeting,
                from,
                話し手,
                型,
                中身,
            } => self.配られたものが来た(
                線の相手,
                meeting,
                from,
                配られたもの::画像 {
                    話し手, 型, 中身
                },
            ),
            Notice::Since { meeting, 最後 } => self.追いつかせる(線の相手, meeting, 最後),
            // **主催が、抜けた分を何件渡したかを言った**（0.1.60）。主催の言い分だけを信じる
            Notice::追いついた {
                meeting,
                件数,
                取り戻せない,
            } => {
                if self.主催か(meeting) || self.主催(meeting) != Some(線の相手) {
                    return vec![手配::捨てた {
                        知らせ: "追いついた",
                        訳: 捨てた訳::主催でない相手からの追いついた,
                    }];
                }
                vec![手配::取り戻した {
                    部屋: meeting,
                    件数,
                    取り戻せない,
                }]
            }
            Notice::Join { .. } | Notice::Leave { .. } | Notice::Signal(_) => {
                self.名簿が動くものが来た(線の相手, 知らせ)
            }
            other => vec![手配::皮に任せる {
                線の相手,
                知らせ: other,
            }],
        }
    }

    /// 主催が配った名簿に、自分の名簿を合わせる。**信じるのは主催の言い分だけ。**
    fn 名簿が来た(
        &mut self,
        線の相手: PublicKey,
        部屋: MeetingId,
        名簿: &Roster,
    ) -> Vec<手配> {
        if self.主催か(部屋) || self.主催(部屋) != Some(線の相手) {
            return vec![手配::捨てた {
                知らせ: "名簿",
                訳: 捨てた訳::主催でない相手からの名簿,
            }];
        }
        let me = self.me;
        let Some(c) = self.棚.get_mut(&部屋) else {
            return Vec::new();
        };
        let (足す, 外す) = roster::名簿の差(c.members(), 名簿.members(), &me, &線の相手);
        let mut 出 = Vec::new();
        for k in &足す {
            if c.admit(*k).is_ok() {
                出.push(手配::画面へ {
                    部屋,
                    出来事: Event::Joined(*k),
                });
                出.push(手配::戸口で迎える { 相手: *k });
            }
        }
        for k in &外す {
            if let Ok(events) = c.on_notice(*k, &Notice::Leave { meeting: 部屋 }) {
                出.extend(events.into_iter().map(|e| 手配::画面へ {
                    部屋, 出来事: e
                }));
            }
        }
        // 合っていれば空。**名簿が動かなかったことも 1 つの答え**（捨てたのではない）
        出
    }

    fn 配られたものが来た(
        &mut self,
        線の相手: PublicKey,
        部屋: MeetingId,
        差出人: PublicKey,
        中身: 配られたもの,
    ) -> Vec<手配> {
        let 主催 = self.主催(部屋);
        if !roster::配られた発言を通すか(&差出人, &線の相手, &self.me, 主催.as_ref())
        {
            return vec![手配::捨てた {
                知らせ: 中身.名(),
                訳: 捨てた訳::差出人が線の相手と違う,
            }];
        }
        let mut 出 = Vec::new();
        let 名簿に居る = self
            .棚
            .get(&部屋)
            .is_some_and(|c| c.members().contains(&差出人));
        if !名簿に居る {
            // **主催は、名簿に居ない送り主へ「居ない」と告げて入り直させる**（0.1.48）。
            // 11-10、主催だけが線の切れを認めて外し、客は主催を相手に残したまま話し続けた。
            // 記すだけでは客は戻らず、主催ごしの配りが 2 時間届かなかった。入り直し（Since → Join）を通れば、
            // 預かった分も 1 回だけ届く。告げた Leave は、受けた側で「送ってきた線の相手（主催）」を外すだけ
            let 告げる = self.主催か(部屋) && 差出人 == 線の相手 && {
                let 今 = std::time::Instant::now();
                let 鍵 = (部屋, 差出人);
                let 前 = self.居ないと告げた.get(&鍵).copied();
                居ないと告げるか(前, 今) && {
                    let 回 = 前.map_or(1, |(_, n)| n + 1);
                    self.居ないと告げた.insert(鍵, (今, 回));
                    true
                }
            };
            出.push(手配::食い違い {
                文: if 告げる {
                    format!(
                        "名簿に居ない相手から部屋への{}が届きました。入り直させています（居ないと告げた）",
                        中身.名()
                    )
                } else {
                    format!("名簿に居ない相手から部屋への{}が届きました", 中身.名())
                },
            });
            if 告げる {
                出.push(手配::送る {
                    宛先: 差出人,
                    知らせ: Notice::Leave { meeting: 部屋 },
                });
            }
        }
        let 知らせ = 中身.知らせに(部屋, 差出人);
        出.push(中身.手配に(部屋, 差出人));
        出.extend(self.控える(部屋, &知らせ));
        // 主催は、その部屋のほかの面々へそのまま配る（差出人は書き換えない・D48）
        if self.主催か(部屋) {
            // **文字だけ預かる**（画像は大きいので預からない・Issue #1）
            if matches!(知らせ, Notice::Text { .. }) {
                self.留守の分を預かる(部屋, 差出人, &知らせ);
            }
            for k in self.線のある面々(部屋) {
                if k != 線の相手 && k != 差出人 {
                    出.push(手配::送る {
                        宛先: k,
                        知らせ: 知らせ.clone(),
                    });
                }
            }
        }
        出
    }

    fn 名簿が動くものが来た(
        &mut self,
        線の相手: PublicKey,
        知らせ: Notice,
    ) -> Vec<手配> {
        let 部屋 = 知らせ.meeting();
        let 主催か = self.主催か(部屋);
        let Some(c) = self.棚.get_mut(&部屋) else {
            return Vec::new();
        };
        match c.on_notice(線の相手, &知らせ) {
            Ok(events) => {
                let mut 出 = Vec::new();
                if events.is_empty()
                    && matches!(知らせ, Notice::Join { .. })
                    && c.members().contains(&線の相手)
                {
                    // 名簿に居る相手の入り直し。名簿は動かさず、画面だけ通話を作り直す（#23）
                    出.push(手配::画面へ入り直し {
                        部屋,
                        相手: 線の相手,
                    });
                }
                // **空振りの退出も答えを返す**（黙って捨てない）。線が切れた時点で外しているので、
                // あとから届いた退出（主催の「もう無い」など）は名簿を動かさない
                if events.is_empty() && matches!(知らせ, Notice::Leave { .. }) {
                    出.push(手配::捨てた {
                        知らせ: 知らせの名(&知らせ),
                        訳: 捨てた訳::もう居ない相手の退出,
                    });
                }
                出.extend(events.iter().cloned().map(|e| 手配::画面へ {
                    部屋, 出来事: e
                }));
                // **入った（入り直した）本人へ、先にいまの名簿を渡す**（0.1.60）。鍵で入ったゲストは
                // 名簿が「自分と主催」だけで、渡さないと主催ごしに届く発言の差出人を知らない
                let 人数 = c.members().len();
                if roster::入った本人へ名簿を渡すか(
                    主催か,
                    matches!(知らせ, Notice::Join { .. }),
                    人数,
                ) && let Some(r) = self.名簿の写し(部屋)
                {
                    出.push(手配::送る {
                        宛先: 線の相手,
                        知らせ: Notice::Invite {
                            meeting: 部屋,
                            roster: r,
                        },
                    });
                }
                // 名簿が動いたら、主催はいまの名簿を配る（画面へ出した後）
                if roster::名簿を配るか(主催か, &events) {
                    出.extend(self.名簿を配る(部屋, Some(線の相手)));
                }
                if 主催か {
                    match 知らせ {
                        // **入り直した相手へ、預かった分を渡す**（名簿を配った後・Issue #1）
                        Notice::Join { .. } => {
                            self.居ないと告げた.remove(&(部屋, 線の相手));
                            // 入った番は最初の 1 回だけ（入り直しでは動かさない）
                            self.入った番.entry((部屋, 線の相手)).or_insert(self.次の番);
                            出.extend(self.預かりを渡す(部屋, 線の相手));
                        }
                        // 自分で抜けた相手の分は捨てる
                        Notice::Leave { .. } => {
                            self.預かり.remove(&(部屋, 線の相手));
                            self.入った番.remove(&(部屋, 線の相手));
                        }
                        _ => {}
                    }
                }
                出
            }
            Err(Error::NotAMember) => vec![手配::捨てた {
                知らせ: 知らせの名(&知らせ),
                訳: 捨てた訳::名簿に居ない相手からの下ごしらえ,
            }],
            Err(_) => vec![手配::捨てた {
                知らせ: 知らせの名(&知らせ),
                訳: 捨てた訳::名簿が受け取らなかった,
            }],
        }
    }
}

/// 文字と画像は同じ道を通る。違いは中身だけ。
enum 配られたもの {
    文字 {
        話し手: Option<String>,
        本文: String,
    },
    画像 {
        話し手: Option<String>,
        型: String,
        中身: Vec<u8>,
    },
}

impl 配られたもの {
    const fn 名(&self) -> &'static str {
        match self {
            Self::文字 { .. } => "文字",
            Self::画像 { .. } => "画像",
        }
    }

    fn 知らせに(&self, 部屋: MeetingId, 差出人: PublicKey) -> Notice {
        match self {
            Self::文字 { 話し手, 本文 } => Notice::Text {
                meeting: 部屋,
                from: 差出人,
                話し手: 話し手.clone(),
                body: 本文.clone(),
            },
            Self::画像 {
                話し手, 型, 中身
            } => Notice::Image {
                meeting: 部屋,
                from: 差出人,
                話し手: 話し手.clone(),
                型: 型.clone(),
                中身: 中身.clone(),
            },
        }
    }

    fn 手配に(self, 部屋: MeetingId, 差出人: PublicKey) -> 手配 {
        match self {
            Self::文字 { 話し手, 本文 } => 手配::文字が届いた {
                部屋,
                差出人,
                話し手,
                本文,
            },
            Self::画像 {
                話し手, 型, 中身
            } => 手配::画像が届いた {
                部屋,
                差出人,
                話し手,
                型,
                中身,
            },
        }
    }
}

/// 記録に書く知らせの名。**中身は書かない。**
#[must_use]
pub const fn 知らせの名(知らせ: &Notice) -> &'static str {
    match 知らせ {
        Notice::Invite { .. } => "名簿",
        Notice::Join { .. } => "参加",
        Notice::Leave { .. } => "退出",
        Notice::外した { .. } => "外した",
        Notice::Signal(_) => "下ごしらえ",
        Notice::Introduce { .. } => "紹介",
        Notice::Text { .. } => "文字",
        Notice::Image { .. } => "画像",
        Notice::Key { .. } => "鍵",
        Notice::Profile { .. } => "名乗り",
        Notice::Link { .. } => "回線",
        Notice::Since { .. } => "追いつき",
        Notice::追いついた { .. } => "追いついた",
        Notice::Presence { .. } => "居場所",
        Notice::書き込み { .. } => "書き込み",
        Notice::受けた { .. } => "受けた",
        _ => "知らせ",
    }
}

pub mod dedupe;
pub mod roster;

#[cfg(test)]
mod tests;

/// **戻りたい部屋を添えて叩かれたとき、主催がどうするか**（0.1.41）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 招く先<T> {
    /// 添えられた部屋を主催している。そこへ招く
    その部屋(T),
    /// 添えられた部屋を主催していない。「もう無い」と返して、部屋を建てない
    もう無い(T),
    /// 部屋が添えられていない（古い戻り方・覚えた相手を呼んだ）。今までどおり選ぶか建てる
    選ぶ,
}

/// 添えられた部屋と、主催している部屋から、招く先を決める。
///
/// **主催していない部屋には招かず、建てもしない** —— 戻りたい部屋でないならゲストは抜けるので、
/// 建てても一時の部屋が増えるだけだった（10-27 に 3 台で見た）。
pub fn 招く先を決める<T: Copy + PartialEq>(
    望み: Option<T>,
    主催している部屋: &[T],
) -> 招く先<T> {
    match 望み {
        Some(id) if 主催している部屋.contains(&id) => 招く先::その部屋(id),
        Some(id) => 招く先::もう無い(id),
        None => 招く先::選ぶ,
    }
}

/// **鍵なしで来た相手を、どの部屋へ招くか**（0.1.35）。`None` なら新しく建てる。
///
/// **自分が主催している部屋にだけ招く。**前は「いま見ている部屋」へ招いていたので、
/// ゲストとして他人の部屋を見ているときに呼ばれると、その部屋の主催の知らない所で
/// **同じ id の部屋が 2 つに割れた**（呼んだ側はゲストの名簿にしか載らず、
/// 主催にもほかのゲストにも見えなかった・10-22 に 3 台で確かめた）。
///
/// 見ている部屋を主催していればそこ、でなければ主催している部屋のどれか（並びの先頭）。
pub fn 招く部屋を選ぶ<T: Copy + PartialEq>(
    見ている: Option<T>,
    主催している部屋: &[T],
) -> Option<T> {
    match 見ている {
        Some(id) if 主催している部屋.contains(&id) => Some(id),
        _ => 主催している部屋.first().copied(),
    }
}
