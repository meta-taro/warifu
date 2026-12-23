//! **机上の網 —— 部屋の食い違いを、席の実機より先に見つける**（0.1.38）。
//!
//! 部屋のバグは、ほぼすべて「主催と客が、それぞれ別に覚えている名簿の食い違い」だった。
//! 立ち上げ直しや線の切れ方で食い違い、2〜3 台を実際につながないと出てこない。
//! 1 台の中の試験では捕まえられず、毎回、席の実機で見つかっていた（0.1.32〜0.1.37）。
//!
//! ここでは**線を使わずに、機械を何台か机の上に並べる。**名簿は本物（`warifu_app::Conference`）、
//! 戻るか・抜けるか・見切るか・居ないと告げるか・どこへ招くかの判断も本物の関数を呼ぶ。
//! 線の上の受け渡し（叩く・招く・入る・抜ける・切れる）だけを、`lib.rs` / `call.rs` /
//! `come_back.rs` の手順どおりに写してある。**写した手順を変えたら、ここも直す。**
//!
//! 見るのは 1 つだけ —— **落ち着いたあと、客が「居る」と思っている部屋に、主催の名簿でも居るか。**

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, HashMap, HashSet};

use warifu_app::Conference;
use warifu_core::PublicKey;
use warifu_meeting::{MeetingId, Notice, Roster, Signal, Step};

use crate::RoomRow;
use crate::call::{招く先, 招く先を決める, 招く部屋を選ぶ, 自分を名簿に足す};
use crate::come_back::{
    居ないと告げるか, 戻ってきた一員か, 戻るべきか, 見切るか, 頼んでいない部屋
};

const 定員: usize = warifu_app::DEFAULT_CAPACITY;

fn 鍵(n: u8) -> PublicKey {
    warifu_core::Seed::from_bytes([n; 32])
        .profile("Personal")
        .device("PC")
        .public_key()
}

/// 机の上の 1 台。**起動をまたいで残るもの**（置き場所）と、**消えるもの**（覚えているだけのもの）を分ける。
struct 機械 {
    鍵: PublicKey,
    起きている: bool,
    /// 起動してから [`crate::come_back::立ち上がりの猶予の秒`] の間か（主催は控えも名簿に入れて配る）
    猶予の間: bool,
    // ── 起動で消える ──
    棚: BTreeMap<MeetingId, Conference>,
    主催たち: HashMap<MeetingId, PublicKey>,
    見ている: Option<MeetingId>,
    /// 戻る先ごとの、主催に繋がったのに別の部屋を教えられた回数（続けて）
    違った: HashMap<MeetingId, u32>,
    // ── 置き場所（起動をまたぐ）──
    /// `room.tsv`。「自分の部屋」は 1 つだけ覚える
    自分の部屋: Option<MeetingId>,
    /// `hosted-rooms.tsv`（0.1.49）。主催した部屋を全部覚え、起動で同じ id に建て直す
    主催した部屋たち: Vec<MeetingId>,
    /// `rejoin.tsv`。戻る先の部屋と、その主催（住所の代わりに鍵）
    帰り道: Vec<(MeetingId, PublicKey)>,
    /// 戸口の名簿。一度通した相手は、次から鍵なしで通す（D31）
    戸口: HashSet<PublicKey>,
    /// `hosted-members.tsv`（0.1.67）。主催した部屋に入って抜けていない相手（`主催した部屋の名簿を控える`）
    控えた名簿: HashMap<MeetingId, HashSet<PublicKey>>,
    /// `hosted-live.tsv`（0.1.74）。主催が最後に配った名簿（`名簿を配る`）
    配った名簿: HashMap<MeetingId, Vec<PublicKey>>,
    /// `room-groups.tsv`（0.1.67）。居る部屋の組（`@男子`）。主催も客も控える
    組: HashMap<MeetingId, BTreeMap<String, Vec<String>>>,
    /// `room-purposes.tsv`（0.1.69）。居る部屋の使い道。主催も客も控える
    使い道: HashMap<MeetingId, String>,
    // ── 起動で消える（`kick.rs` の締め出し）──
    /// 主催が外した相手（部屋ごと）
    締め出し: HashMap<MeetingId, HashSet<PublicKey>>,
}

impl 機械 {
    fn new(n: u8) -> Self {
        Self {
            鍵: 鍵(n),
            起きている: false,
            猶予の間: false,
            棚: BTreeMap::new(),
            主催たち: HashMap::new(),
            見ている: None,
            違った: HashMap::new(),
            自分の部屋: None,
            主催した部屋たち: Vec::new(),
            帰り道: Vec::new(),
            戸口: HashSet::new(),
            控えた名簿: HashMap::new(),
            配った名簿: HashMap::new(),
            組: HashMap::new(),
            使い道: HashMap::new(),
            締め出し: HashMap::new(),
        }
    }

    /// その部屋の、その名前の組（無ければ `None`）。
    fn 組_(&self, 部屋: MeetingId, 名前: &str) -> Option<Vec<String>> {
        self.組.get(&部屋).and_then(|棚| 棚.get(名前)).cloned()
    }

    /// 組を控える（`Vault::save_room_group`）。面々が空なら、その組を消す。
    fn 組を控える(&mut self, 部屋: MeetingId, 名前: &str, 面々: &[String]) {
        let 棚 = self.組.entry(部屋).or_default();
        if 面々.is_empty() {
            棚.remove(名前);
        } else {
            棚.insert(名前.to_owned(), 面々.to_vec());
        }
    }

    /// 使い道を控える（`Vault::save_room_purpose`）。空なら消す。
    fn 使い道を控える(&mut self, 部屋: MeetingId, 文: &str) {
        if 文.is_empty() {
            self.使い道.remove(&部屋);
        } else {
            self.使い道.insert(部屋, 文.to_owned());
        }
    }

    /// `ルームの並び`（lib.rs）と同じ形。覚えていない部屋は自分が建てたもの
    fn 部屋の並び(&self) -> Vec<RoomRow> {
        self.棚
            .values()
            .map(|c| RoomRow {
                id: c.id().to_string(),
                members: c.members().len(),
                host: self
                    .主催たち
                    .get(&c.id())
                    .is_none_or(|主催| *主催 == self.鍵),
                host_key: crate::key_to_string(
                    self.主催たち.get(&c.id()).copied().unwrap_or(self.鍵),
                ),
                member_keys: c
                    .members()
                    .iter()
                    .map(|k| crate::key_to_string(*k))
                    .collect(),
                host_linked: true,
            })
            .collect()
    }

    fn 主催している部屋(&self) -> Vec<MeetingId> {
        let mut 並び: Vec<MeetingId> = self
            .棚
            .keys()
            .filter(|id| self.主催たち.get(id).is_none_or(|主催| *主催 == self.鍵))
            .copied()
            .collect();
        並び.sort_by_key(ToString::to_string);
        並び
    }

    fn 居ると思っている(&self, 部屋: MeetingId, 相手: PublicKey) -> bool {
        self.棚
            .get(&部屋)
            .is_some_and(|c| c.members().contains(&相手))
    }
}

/// 机の上の網。線は向きを持たない（どちらかが落ちれば切れる）。
struct 網 {
    機械たち: Vec<機械>,
    線: HashSet<(usize, usize)>,
    /// 主催が「居ない」と告げた回数（告げられた客は入り直しに回り、そろうまで待たされる）
    告げた: usize,
    /// 客が、主催の配った名簿に合わせて「退室」と見た相手（客の番号・出た相手）。
    /// 主催の立ち上がり直しで、戻る途中の人を出たと見せていた（12-16）
    退室と見えた: Vec<(usize, PublicKey)>,
    /// **片向きだけ届かない叩き**（叩く側・叩かれる側）。12-23、客から主催への叩きだけが 7 分届かず、
    /// 主催から客への線は張れた
    届かない: HashSet<(usize, usize)>,
    /// 主催が控えから名簿へ戻したとき、戻した本人へも名簿を返すか（0.1.77。偽は 0.1.76 までの主催）
    戻した本人へ名簿を返す: bool,
}

fn 組(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
}

impl 網 {
    fn new(台数: u8) -> Self {
        Self {
            機械たち: (1..=台数).map(機械::new).collect(),
            線: HashSet::new(),
            告げた: 0,
            退室と見えた: Vec::new(),
            届かない: HashSet::new(),
            戻した本人へ名簿を返す: true,
        }
    }

    fn 繋がっている(&self, a: usize, b: usize) -> bool {
        self.線.contains(&組(a, b))
    }

    fn 番号(&self, 鍵: PublicKey) -> usize {
        self.機械たち.iter().position(|m| m.鍵 == 鍵).unwrap()
    }

    /// **起動する**（`host_meeting`）。前に主催していた部屋を同じ id で建て直す。
    fn 起動(&mut self, i: usize) {
        let m = &mut self.機械たち[i];
        m.起きている = true;
        m.猶予の間 = true;
        let c = match m.自分の部屋 {
            Some(id) => Conference::host_with_id(m.鍵, 定員, id).unwrap(),
            None => Conference::host(m.鍵, 定員).unwrap(),
        };
        let id = c.id();
        m.棚.insert(id, c);
        m.主催たち.insert(id, m.鍵);
        m.見ている.get_or_insert(id);
        m.自分の部屋 = Some(id);
        // 0.1.49：控えた主催の部屋を、同じ id で全部建て直す（`控えた主催の部屋を建て直す`）
        if !m.主催した部屋たち.contains(&id) {
            m.主催した部屋たち.push(id);
        }
        for 部屋 in m.主催した部屋たち.clone() {
            if !m.棚.contains_key(&部屋) {
                m.棚.insert(部屋, Conference::host_with_id(m.鍵, 定員, 部屋).unwrap());
                m.主催たち.insert(部屋, m.鍵);
            }
        }
    }

    /// **もう 1 つ部屋を建てて、人がそれを見る**（`招く部屋を用意する`・画面の［招く］）。
    fn 部屋を建てる(&mut self, i: usize) -> MeetingId {
        let m = &mut self.機械たち[i];
        let c = Conference::host(m.鍵, 定員).unwrap();
        let id = c.id();
        m.棚.insert(id, c);
        m.主催たち.insert(id, m.鍵);
        m.見ている = Some(id);
        m.主催した部屋たち.push(id);
        id
    }

    /// **落とす。**`気づく` が偽なら、相手は線が切れたことに気づかない ——
    /// 本番で、落ちた側が**すぐ別の部屋の用事で繋ぎ直す**と、古い線の後始末が
    /// 「入り直している」として何も触らない（lib.rs の `私のままだった`）。
    fn 落とす(&mut self, i: usize, 気づく: bool) {
        let 落ちた鍵 = self.機械たち[i].鍵;
        let m = &mut self.機械たち[i];
        m.起きている = false;
        m.棚.clear();
        m.主催たち.clear();
        m.見ている = None;
        m.違った.clear();
        m.締め出し.clear();
        let 相手たち: Vec<usize> = (0..self.機械たち.len())
            .filter(|&j| j != i && self.繋がっている(i, j))
            .collect();
        for j in 相手たち {
            self.線.remove(&組(i, j));
            if 気づく {
                self.線が切れた(j, 落ちた鍵);
            }
        }
    }

    /// **線が切れた**（lib.rs の後始末）。その相手を、すべての部屋の名簿から外す。
    fn 線が切れた(&mut self, j: usize, 相手: PublicKey) {
        for c in self.機械たち[j].棚.values_mut() {
            let ルーム = c.id();
            let _ = c.on_notice(相手, &Notice::Leave { meeting: ルーム });
        }
    }

    /// **鍵なしで叩く**（`call.rs` → 主催の戸口 → `招く部屋を用意する` → `Notice::Invite` → `Join`）。
    /// 招かれた部屋を返す。戸口が知らなければ断られる（`None`）。
    fn 叩く(&mut self, 客: usize, 主催: usize) -> Option<MeetingId> {
        self.戻りたい部屋を添えて叩く(客, 主催, None)
    }

    /// **戻りたい部屋を添えて叩く**（0.1.41・`come_back` → `call::住所へ呼ぶ`）。
    /// 主催はその部屋を主催していればそこへ招き、していなければ「もう無い」と返して建てない。
    fn 戻りたい部屋を添えて叩く(
        &mut self,
        客: usize,
        主催: usize,
        望み: Option<MeetingId>,
    ) -> Option<MeetingId> {
        if !self.機械たち[客].起きている
            || !self.機械たち[主催].起きている
            || self.届かない.contains(&(客, 主催))
        {
            return None;
        }
        let 客の鍵 = self.機械たち[客].鍵;
        let 主催の鍵 = self.機械たち[主催].鍵;
        if !self.機械たち[主催].戸口.contains(&客の鍵) {
            return None;
        }
        self.線.insert(組(客, 主催));
        // 線がついたら、叩いた側も、主催している部屋の名簿を確かめる（lib.rs の `汲む`・0.1.61）
        self.線がついて主催が確かめる(客, 主催);
        // 主催：招く部屋を選ぶ。主催している部屋が無ければ建てる（見る部屋は奪わない）
        let 部屋 = {
            let h = &mut self.機械たち[主催];
            let 選んだ = match 招く先を決める(望み, &h.主催している部屋()) {
                招く先::その部屋(id) => Some(id),
                招く先::もう無い(_) => return None,
                招く先::選ぶ => 招く部屋を選ぶ(h.見ている, &h.主催している部屋()),
            };
            match 選んだ {
                Some(id) => id,
                None => {
                    let c = Conference::host(h.鍵, 定員).unwrap();
                    let id = c.id();
                    h.棚.insert(id, c);
                    h.主催たち.insert(id, h.鍵);
                    h.見ている.get_or_insert(id);
                    h.主催した部屋たち.push(id);
                    id
                }
            }
        };
        // 主催：`call::招く` —— 自分を先頭に、ほかの面々を載せた名簿を渡す
        let 名簿 = {
            let c = &self.機械たち[主催].棚[&部屋];
            let mut r = Roster::with_capacity(c.me(), c.capacity()).unwrap();
            for k in c.members() {
                if *k != c.me() {
                    let _ = r.add(*k);
                }
            }
            r
        };
        // 客：招かれた部屋に入る。主催を覚え、帰り道を書き置く（0.1.35）
        {
            let g = &mut self.機械たち[客];
            let 名簿 = 自分を名簿に足す(名簿, g.鍵);
            g.棚.insert(部屋, Conference::joined(g.鍵, 部屋, 名簿));
            g.主催たち.insert(部屋, 主催の鍵);
            g.見ている.get_or_insert(部屋);
            if !g.帰り道.iter().any(|(id, _)| *id == 部屋) {
                g.帰り道.push((部屋, 主催の鍵));
            }
            // 主催の戸口が通したのと同じく、客の戸口も主催を覚える（相手からも呼べる）
            g.戸口.insert(主催の鍵);
        }
        // 客 → 主催：Join
        let events = self.機械たち[主催]
            .棚
            .get_mut(&部屋)
            .unwrap()
            .on_notice(客の鍵, &Notice::Join { meeting: 部屋 })
            .unwrap_or_default();
        self.名簿を控える(主催, 部屋, &events);
        // 主催：名簿が動いたら、ほかの客へ配る（0.1.39）
        if crate::roster_sync::名簿を配るか(true, &events) {
            self.名簿を配る(主催, 部屋, Some(客の鍵));
        }
        // 主催：入った客へ、いまの組を全部渡す（0.1.67・`room_group::新入りへ渡す`）
        let 組たち: Vec<(String, Vec<String>)> = self.機械たち[主催]
            .組
            .get(&部屋)
            .map(|棚| 棚.iter().map(|(n, m)| (n.clone(), m.clone())).collect())
            .unwrap_or_default();
        for (名前, 面々) in 組たち {
            self.組が届く(客, 主催, 主催の鍵, 部屋, &名前, &面々);
        }
        // 主催：入った客へ、いまの使い道を渡す（0.1.69・`room_purpose::新入りへ渡す`）。空でも渡す
        let 使い道 = self.機械たち[主催]
            .使い道
            .get(&部屋)
            .cloned()
            .unwrap_or_default();
        self.使い道が届く(客, 主催, 部屋, &使い道);
        Some(部屋)
    }

    /// **組を決める**（0.1.67・`room_group::決める`）。控えて、その部屋の相手（線のある相手）へ渡す。
    fn 組を決める(&mut self, i: usize, 部屋: MeetingId, 名前: &str, 面々: &[String]) {
        let 自分 = self.機械たち[i].鍵;
        self.機械たち[i].組を控える(部屋, 名前, 面々);
        let 相手たち: Vec<PublicKey> = self.機械たち[i]
            .棚
            .get(&部屋)
            .map(|c| c.members().iter().copied().filter(|k| *k != 自分).collect())
            .unwrap_or_default();
        for k in 相手たち {
            let j = self.番号(k);
            if self.繋がっている(i, j) {
                self.組が届く(j, i, 自分, 部屋, 名前, 面々);
            }
        }
    }

    /// **使い道を書く**（0.1.69・`room_purpose::書く`）。主催でなければ断る（`false`）。
    /// 控えて、その部屋の相手（線のある相手）へ渡す。
    fn 使い道を書く(&mut self, i: usize, 部屋: MeetingId, 文: &str) -> bool {
        let 自分 = self.機械たち[i].鍵;
        let 主催 = self.機械たち[i].主催たち.get(&部屋).copied();
        if !crate::room_purpose::書けるか(自分, 主催) {
            return false;
        }
        let 文 = crate::room_purpose::揃える(文);
        self.機械たち[i].使い道を控える(部屋, &文);
        let 相手たち: Vec<PublicKey> = self.機械たち[i]
            .棚
            .get(&部屋)
            .map(|c| c.members().iter().copied().filter(|k| *k != 自分).collect())
            .unwrap_or_default();
        for k in 相手たち {
            let j = self.番号(k);
            if self.繋がっている(i, j) {
                self.使い道が届く(j, i, 部屋, &文);
            }
        }
        true
    }

    /// **使い道が届いた**（0.1.69・lib.rs の受け口と `room_purpose::届いた`）。
    /// 居ない部屋あて・主催から直に来たのでないものは捨てる。配り直しはしない（書くのは主催だけなので、主催が全員へ渡す）。
    fn 使い道が届く(&mut self, j: usize, 経路: usize, 部屋: MeetingId, 文: &str) {
        if !self.機械たち[j].起きている || !self.機械たち[j].棚.contains_key(&部屋)
        {
            return;
        }
        let 主催 = self.機械たち[j].主催たち.get(&部屋).copied();
        if !crate::room_purpose::受け取るか(self.機械たち[経路].鍵, 主催) {
            return;
        }
        self.機械たち[j].使い道を控える(部屋, 文);
    }

    /// **組が届いた**（0.1.67・lib.rs の受け口と `room_group::届いた`）。
    /// 居ない部屋あては捨てる。受け取ったうえで主催なら、線のある相手（経路の相手を除く）へ配り直す（`他へ配る`）。
    fn 組が届く(
        &mut self,
        j: usize,
        経路: usize,
        決めた人: PublicKey,
        部屋: MeetingId,
        名前: &str,
        面々: &[String],
    ) {
        if !self.機械たち[j].起きている || !self.機械たち[j].棚.contains_key(&部屋)
        {
            return;
        }
        let 主催 = self.機械たち[j].主催たち.get(&部屋).copied();
        let 経路の相手 = self.機械たち[経路].鍵;
        if !crate::room_group::受け取るか(決めた人, 経路の相手, 主催) {
            return;
        }
        self.機械たち[j].組を控える(部屋, 名前, 面々);
        let 自分 = self.機械たち[j].鍵;
        if 主催.is_none_or(|h| h == 自分) {
            let 先: Vec<usize> = (0..self.機械たち.len())
                .filter(|&x| x != j && x != 経路 && self.繋がっている(j, x))
                .collect();
            for x in 先 {
                self.組が届く(x, j, 決めた人, 部屋, 名前, 面々);
            }
        }
    }

    /// **主催した部屋の名簿を控える**（0.1.67・lib.rs の `主催した部屋の名簿を控える`）。
    /// 入ったら足し、抜けた・外したら消す。ゲストの部屋は控えない
    fn 名簿を控える(&mut self, i: usize, 部屋: MeetingId, events: &[warifu_app::Event]) {
        let m = &mut self.機械たち[i];
        if !crate::roster_sync::主催か(m.主催たち.get(&部屋), &m.鍵) {
            return;
        }
        let 控え = m.控えた名簿.entry(部屋).or_default();
        for e in events {
            match e {
                warifu_app::Event::Joined(k) => {
                    控え.insert(*k);
                }
                warifu_app::Event::Left(k) => {
                    控え.remove(k);
                }
                _ => {}
            }
        }
    }

    /// **線を張り直す**（ゲストの `redial`・帰り道の線）。名簿は触らない
    fn 線をつなぎ直す(&mut self, a: usize, b: usize) {
        if self.機械たち[a].起きている && self.機械たち[b].起きている {
            self.線.insert(組(a, b));
        }
    }

    /// **主催が客を外す**（`kick::外す`）。`届く` が偽なら、客へ「外した」も「居ない」も届かなかった形
    fn 外す(&mut self, 主催: usize, 部屋: MeetingId, 客: usize, 届く: bool) {
        let 客の鍵 = self.機械たち[客].鍵;
        let events = self.機械たち[主催]
            .棚
            .get_mut(&部屋)
            .unwrap()
            .on_notice(客の鍵, &Notice::Leave { meeting: 部屋 })
            .unwrap();
        self.名簿を控える(主催, 部屋, &events);
        self.機械たち[主催]
            .締め出し
            .entry(部屋)
            .or_default()
            .insert(客の鍵);
        if 届く {
            self.外したと告げる(主催, 部屋, 客);
        }
    }

    /// **主催が、外した客へ告げる**（`kick::外す`・受け口の締め出し）。「外した」と `Leave` を順に送る。
    /// 客は「外した」で部屋を畳む（lib.rs の受け口 → `kick::外された`）。畳んだあとの `Leave` は知らない部屋あて
    fn 外したと告げる(&mut self, 主催: usize, 部屋: MeetingId, 客: usize) {
        let 主催の鍵 = self.機械たち[主催].鍵;
        for 知らせ in crate::kick::外したと告げる知らせ(部屋) {
            let g = &self.機械たち[客];
            if matches!(知らせ, Notice::外した { .. }) {
                if crate::kick::外されたと受けるか(g.主催たち.get(&部屋), &主催の鍵, &g.鍵)
                    && g.棚.contains_key(&部屋)
                {
                    self.畳む(客, 部屋);
                }
                continue;
            }
            if let Some(c) = self.機械たち[客].棚.get_mut(&部屋) {
                let _ = c.on_notice(主催の鍵, &知らせ);
            }
        }
    }

    /// **鍵（割符）で入り直す**（`会議キーで入る`）。客は返事を待たずに、線の上で Join を送る。
    /// 主催は受け口（lib.rs の `汲む`）で受ける
    fn 鍵で入り直す(&mut self, 客: usize, 主催: usize, 部屋: MeetingId) {
        let 主催の鍵 = self.機械たち[主催].鍵;
        self.線.insert(組(客, 主催));
        {
            let g = &mut self.機械たち[客];
            let 名簿 = {
                let mut r = Roster::with_capacity(g.鍵, 定員).unwrap();
                let _ = r.add(主催の鍵);
                r
            };
            g.棚.insert(部屋, Conference::joined(g.鍵, 部屋, 名簿));
            g.主催たち.insert(部屋, 主催の鍵);
        }
        self.主催が受ける(主催, 客, &Notice::Join { meeting: 部屋 });
    }

    /// **主催の受け口**（lib.rs の `汲む` の、入る知らせの扱い）
    fn 主催が受ける(&mut self, 主催: usize, 客: usize, 知らせ: &Notice) {
        let 客の鍵 = self.機械たち[客].鍵;
        let 部屋 = 知らせ.meeting();
        // 0.1.67：外した相手の知らせは名簿へ渡さず、「外した」と告げて捨てる
        let 捨てる = {
            let h = &self.機械たち[主催];
            crate::kick::締め出した相手の知らせを捨てるか(
                crate::roster_sync::主催か(h.主催たち.get(&部屋), &h.鍵),
                h.締め出し.get(&部屋).is_some_and(|面々| 面々.contains(&客の鍵)),
                matches!(知らせ, Notice::Leave { .. }),
            )
        };
        if 捨てる {
            self.外したと告げる(主催, 部屋, 客);
            return;
        }
        let Some(c) = self.機械たち[主催].棚.get_mut(&部屋) else {
            return;
        };
        let events = c.on_notice(客の鍵, 知らせ).unwrap_or_default();
        self.名簿を控える(主催, 部屋, &events);
        if crate::roster_sync::名簿を配るか(true, &events) {
            self.名簿を配る(主催, 部屋, Some(客の鍵));
        }
    }

    /// **線がついたあと、主催している部屋の名簿を確かめる**（lib.rs の `汲む` の 10 秒後・0.1.61／0.1.67）。
    /// 名簿に居ない相手が控えに居れば、告げずに名簿へ戻す（`戻ってきた一員を通す`）。
    fn 線がついて主催が確かめる(&mut self, 主催: usize, 相手: usize) {
        let 相手の鍵 = self.機械たち[相手].鍵;
        for 部屋 in self.機械たち[主催].主催している部屋() {
            let 戻す = {
                let h = &self.機械たち[主催];
                戻ってきた一員か(
                    true,
                    h.居ると思っている(部屋, 相手の鍵),
                    h.控えた名簿.get(&部屋).is_some_and(|面々| 面々.contains(&相手の鍵)),
                    h.締め出し.get(&部屋).is_some_and(|面々| 面々.contains(&相手の鍵)),
                )
            };
            if !戻す {
                continue;
            }
            let events = self.機械たち[主催]
                .棚
                .get_mut(&部屋)
                .unwrap()
                .on_notice(相手の鍵, &Notice::Join { meeting: 部屋 })
                .unwrap_or_default();
            self.名簿を控える(主催, 部屋, &events);
            if crate::roster_sync::名簿を配るか(true, &events) {
                self.名簿を配る(主催, 部屋, Some(相手の鍵));
            }
            // 0.1.77：戻した本人にも名簿を返す
            if self.戻した本人へ名簿を返す {
                self.主催の名簿が届く(相手, 主催, 部屋);
            }
        }
    }

    /// 主催のいまの名簿（主催が先頭）。
    fn 主催の名簿(&self, 主催: usize, 部屋: MeetingId) -> Option<Roster> {
        let c = self.機械たち[主催].棚.get(&部屋)?;
        let mut r = Roster::with_capacity(c.me(), c.capacity()).unwrap();
        for k in c.members() {
            if *k != c.me() {
                let _ = r.add(*k);
            }
        }
        Some(r)
    }

    /// **主催の名簿が、張られている線で客に届く**（`Notice::Invite`・lib.rs の受け）。
    /// 客がその部屋を持っていなければ、`居ない部屋へ届いた` の手に従う（0.1.77）。
    fn 主催の名簿が届く(&mut self, 客: usize, 主催: usize, 部屋: MeetingId) {
        if !self.繋がっている(客, 主催) || !self.機械たち[客].起きている {
            return;
        }
        if self.機械たち[客].棚.contains_key(&部屋) {
            return; // 持っている部屋の名簿合わせは `名簿を配る` が写している
        }
        let 主催の鍵 = self.機械たち[主催].鍵;
        let 手 = {
            let g = &self.機械たち[客];
            let 帰り道の主催 = g.帰り道.iter().find(|(id, _)| *id == 部屋).map(|(_, k)| *k);
            crate::come_back::居ない部屋へ届いたとき(帰り道の主催.as_ref(), &主催の鍵, true, false)
        };
        if 手 != crate::come_back::居ない部屋への手::名簿で入る {
            return;
        }
        let Some(名簿) = self.主催の名簿(主催, 部屋) else {
            return;
        };
        let g = &mut self.機械たち[客];
        let 名簿 = 自分を名簿に足す(名簿, g.鍵);
        g.棚.insert(部屋, Conference::joined(g.鍵, 部屋, 名簿));
        g.主催たち.insert(部屋, 主催の鍵);
        g.見ている.get_or_insert(部屋);
        let 客の鍵 = g.鍵;
        // 客 → 主催：Join（名簿に居るので何も動かない）
        if let Some(c) = self.機械たち[主催].棚.get_mut(&部屋) {
            let _ = c.on_notice(客の鍵, &Notice::Join { meeting: 部屋 });
        }
    }

    /// **主催が部屋で話す**（発言・下ごしらえを、名簿の面々へ送る）。客がその部屋を持っていなければ、
    /// 0.1.77 の客は張られている線で「入る」と伝え、主催は入った本人へ名簿を返す（0.1.60）。
    fn 主催が話す(&mut self, 主催: usize, 部屋: MeetingId) {
        let 主催の鍵 = self.機械たち[主催].鍵;
        let Some(c) = self.機械たち[主催].棚.get(&部屋) else {
            return;
        };
        let 面々: Vec<PublicKey> = c.members().iter().copied().filter(|k| *k != 主催の鍵).collect();
        for k in 面々 {
            let g = self.番号(k);
            if !self.繋がっている(主催, g)
                || !self.機械たち[g].起きている
                || self.機械たち[g].棚.contains_key(&部屋)
            {
                continue;
            }
            let 手 = {
                let gm = &self.機械たち[g];
                let 帰り道の主催 = gm.帰り道.iter().find(|(id, _)| *id == 部屋).map(|(_, k)| *k);
                crate::come_back::居ない部屋へ届いたとき(帰り道の主催.as_ref(), &主催の鍵, false, false)
            };
            if 手 == crate::come_back::居ない部屋への手::入りたいと言う {
                // 主催：入った本人へ、先にいまの名簿を渡す（0.1.60）
                self.主催の名簿が届く(g, 主催, 部屋);
            }
        }
    }

    /// **主催がいまの名簿をゲストへ配り、ゲストが合わせる**（`roster_sync`・lib.rs の `名簿を配る`）。
    /// 線がつながっている相手にだけ届く。`除く` は入った本人（入るときに名簿を渡している）。
    fn 名簿を配る(&mut self, 主催: usize, 部屋: MeetingId, 除く: Option<PublicKey>) {
        let 主催の鍵 = self.機械たち[主催].鍵;
        let 名簿: Vec<PublicKey> = {
            let h = &self.機械たち[主催];
            let 前に配った: Vec<PublicKey> = h.配った名簿.get(&部屋).cloned().unwrap_or_default();
            let 締め出し: Vec<PublicKey> = h
                .締め出し
                .get(&部屋)
                .map(|k| k.iter().copied().collect())
                .unwrap_or_default();
            crate::come_back::配る名簿の面々(
                h.棚[&部屋].members(),
                &前に配った,
                &締め出し,
                h.猶予の間,
            )
        };
        self.機械たち[主催].配った名簿.insert(
            部屋,
            名簿.iter().copied().filter(|k| *k != 主催の鍵).collect(),
        );
        for k in &名簿 {
            if *k == 主催の鍵 || Some(*k) == 除く {
                continue;
            }
            let g = self.番号(*k);
            if !self.繋がっている(主催, g) || !self.機械たち[g].起きている {
                continue;
            }
            let gm = &mut self.機械たち[g];
            // ゲスト：主催から来た名簿だけを信じる。自分が主催なら自分の名簿が正（lib.rs の Invite の受けと同じ判定）
            if gm.主催たち.get(&部屋) != Some(&主催の鍵)
                || crate::roster_sync::主催か(gm.主催たち.get(&部屋), &gm.鍵)
            {
                continue;
            }
            let Some(c) = gm.棚.get_mut(&部屋) else {
                continue;
            };
            let (足す, 外す) =
                crate::roster_sync::名簿の差(c.members(), &名簿, &gm.鍵, &主催の鍵);
            for 相手 in 足す {
                let _ = c.admit(相手);
                gm.戸口.insert(相手);
            }
            for 相手 in 外す {
                let 出た = c
                    .on_notice(相手, &Notice::Leave { meeting: 部屋 })
                    .unwrap_or_default();
                if 出た.iter().any(|e| matches!(e, warifu_app::Event::Left(_))) {
                    self.退室と見えた.push((g, 相手));
                }
            }
        }
    }

    /// **立ち上がりの猶予が明ける**（lib.rs の `猶予が明けたら名簿を配り直す`）。
    /// 控えに居て戻らなかった相手がいる部屋だけ、いまの名簿を配り直す（ここで初めて出たと見える）
    fn 猶予が明ける(&mut self, i: usize) {
        self.機械たち[i].猶予の間 = false;
        let 部屋たち: Vec<MeetingId> = self.機械たち[i].主催している部屋();
        for 部屋 in 部屋たち {
            let m = &self.機械たち[i];
            let 戻らない = m.配った名簿.get(&部屋).is_some_and(|前| {
                前
                    .iter()
                    .any(|k| !m.棚.get(&部屋).is_some_and(|c| c.members().contains(k)))
            });
            if 戻らない {
                self.名簿を配る(i, 部屋, None);
            }
        }
    }

    /// **部屋を畳む**（`部屋を畳む`）。その部屋の相手へ Leave を告げ、部屋と帰り道を落とす。
    fn 畳む(&mut self, i: usize, 部屋: MeetingId) {
        let 自分 = self.機械たち[i].鍵;
        let 相手たち: Vec<PublicKey> = self.機械たち[i]
            .棚
            .get(&部屋)
            .map(|c| c.members().iter().copied().filter(|k| *k != 自分).collect())
            .unwrap_or_default();
        for k in 相手たち {
            let j = self.番号(k);
            if !self.繋がっている(i, j) {
                continue;
            }
            // 主催かは覚えた主催で決める（0.1.40・lib.rs と同じ読み）。棚を触る前に読む
            let 主催か = crate::roster_sync::主催か(
                self.機械たち[j].主催たち.get(&部屋),
                &self.機械たち[j].鍵,
            );
            if let Some(c) = self.機械たち[j].棚.get_mut(&部屋) {
                let events = c
                    .on_notice(自分, &Notice::Leave { meeting: 部屋 })
                    .unwrap_or_default();
                self.名簿を控える(j, 部屋, &events);
                // 主催なら、抜けたあとの名簿をほかの客へ配る（0.1.39）
                if crate::roster_sync::名簿を配るか(主催か, &events) {
                    self.名簿を配る(j, 部屋, Some(自分));
                }
            }
        }
        let m = &mut self.機械たち[i];
        m.棚.remove(&部屋);
        m.帰り道.retain(|(id, _)| *id != 部屋);
        m.主催した部屋たち.retain(|id| *id != 部屋);
        m.控えた名簿.remove(&部屋);
        // 0.1.67：その部屋の組も消す（`room_group::畳む`）
        m.組.remove(&部屋);
        // 0.1.69：その部屋の使い道も消す（`room_purpose::畳む`）
        m.使い道.remove(&部屋);
        if m.見ている == Some(部屋) {
            m.見ている = m.棚.keys().next().copied();
        }
    }

    /// **見張りを 1 回まわす**（`come_back::見張る` の 1 周。待ち時間は飛ばす）。
    fn 見張り(&mut self, i: usize) {
        if !self.機械たち[i].起きている {
            return;
        }
        let 帰り道 = self.機械たち[i].帰り道.clone();
        for (部屋, 主催の鍵) in 帰り道 {
            // 見切ったあとは帰り道ごと消えている
            if !self.戻るか(i, 部屋) || !self.機械たち[i].帰り道.iter().any(|(id, _)| *id == 部屋)
            {
                continue;
            }
            let 前: Vec<MeetingId> = self.機械たち[i].棚.keys().copied().collect();
            let 主催 = self.番号(主催の鍵);
            // 主催に「その部屋はもう無い」と言われたら、1 回で見切る（0.1.41・`come_back::戻る`）
            let もう無い = {
                let h = &self.機械たち[主催];
                h.起きている
                    && h.戸口.contains(&self.機械たち[i].鍵)
                    && (matches!(招く先を決める(Some(部屋), &h.主催している部屋()), 招く先::もう無い(_))
                        // 待受の締め出し（11-12）：外した相手には「もう無い」と答える
                        || h.締め出し.get(&部屋).is_some_and(|面々| 面々.contains(&self.機械たち[i].鍵)))
            };
            if もう無い {
                self.見切る(i, 部屋);
                continue;
            }
            let 繋がった = self.戻りたい部屋を添えて叩く(i, 主催, Some(部屋)).is_some();
            let 後: Vec<MeetingId> = self.機械たち[i].棚.keys().copied().collect();
            let 戻る先 = 後.iter().copied().find(|m| *m == 部屋);
            for 余計 in 頼んでいない部屋(&前, &後, 戻る先) {
                self.畳む(i, 余計);
            }
            // 戻れたかは、本番と同じく `戻るべきか` を見直して決める（`いま戻る先`）
            if !self.戻るか(i, 部屋) {
                self.機械たち[i].違った.remove(&部屋);
                continue;
            }
            let 違った = if 繋がった {
                self.機械たち[i].違った.get(&部屋).copied().unwrap_or(0) + 1
            } else {
                0
            };
            self.機械たち[i].違った.insert(部屋, 違った);
            if 見切るか(違った) {
                self.見切る(i, 部屋);
            }
        }
    }

    /// `come_back::戻るべきか` に、その機械から見た部屋の並びと線を渡す。
    fn 戻るか(&self, i: usize, 部屋: MeetingId) -> bool {
        let 並び = self.機械たち[i].部屋の並び();
        let 繋がっている鍵: Vec<String> = (0..self.機械たち.len())
            .filter(|&j| self.繋がっている(i, j))
            .map(|j| crate::key_to_string(self.機械たち[j].鍵))
            .collect();
        戻るべきか(Some(&部屋.to_string()), &並び, |k| {
            繋がっている鍵.iter().any(|c| c == k)
        })
    }

    /// **使わない線が閉じる。**両側が気づき、互いを名簿から外す（外せる分だけ）。
    fn 線を閉じる(&mut self, a: usize, b: usize) {
        if self.線.remove(&組(a, b)) {
            let (ka, kb) = (self.機械たち[a].鍵, self.機械たち[b].鍵);
            self.線が切れた(a, kb);
            self.線が切れた(b, ka);
        }
    }

    /// `come_back::見切る`。自分のほかに誰も居なければ畳み、居れば帰り道だけ忘れる。
    fn 見切る(&mut self, i: usize, 部屋: MeetingId) {
        self.機械たち[i].違った.remove(&部屋);
        let 誰も居ない = self.機械たち[i]
            .棚
            .get(&部屋)
            .is_none_or(|c| c.members().len() <= 1);
        if 誰も居ない && self.機械たち[i].棚.contains_key(&部屋) {
            self.畳む(i, 部屋);
        } else {
            self.機械たち[i].帰り道.retain(|(id, _)| *id != 部屋);
        }
    }

    /// **下ごしらえを送る**（画面が通話を作るたび）。その部屋の名簿の相手へ 1 通ずつ。
    /// 受けた側が名簿に居ないとして断り、自分が主催なら「居ない」と告げる（0.1.37）。
    fn 下ごしらえ(&mut self, i: usize, 部屋: MeetingId) {
        let 自分 = self.機械たち[i].鍵;
        let Some(c) = self.機械たち[i].棚.get(&部屋) else {
            return;
        };
        let 相手たち: Vec<PublicKey> = c.members().iter().copied().filter(|k| *k != 自分).collect();
        for k in 相手たち {
            let j = self.番号(k);
            if !self.繋がっている(i, j) {
                continue;
            }
            let 合図 = Notice::Signal(Signal::new(部屋, Step::Offer, Vec::new()));
            // 0.1.67：控えに居る相手なら、断る前に名簿へ戻す（lib.rs の `戻ってきた一員を通す`）
            let 戻す = {
                let h = &self.機械たち[j];
                h.棚.contains_key(&部屋)
                    && 戻ってきた一員か(
                        crate::roster_sync::主催か(h.主催たち.get(&部屋), &h.鍵),
                        h.居ると思っている(部屋, 自分),
                        h.控えた名簿.get(&部屋).is_some_and(|面々| 面々.contains(&自分)),
                        false,
                    )
            };
            if 戻す {
                let events = self.機械たち[j]
                    .棚
                    .get_mut(&部屋)
                    .unwrap()
                    .on_notice(自分, &Notice::Join { meeting: 部屋 })
                    .unwrap_or_default();
                self.名簿を控える(j, 部屋, &events);
                if crate::roster_sync::名簿を配るか(true, &events) {
                    self.名簿を配る(j, 部屋, Some(自分));
                }
            }
            let 断った = match self.機械たち[j].棚.get_mut(&部屋) {
                Some(c) => matches!(c.on_notice(自分, &合図), Err(warifu_app::Error::NotAMember)),
                None => false,
            };
            let 告げる = {
                let h = &self.機械たち[j];
                居ないと告げるか(断った, h.主催たち.get(&部屋), &h.鍵, true)
            };
            if 告げる {
                self.告げた += 1;
            }
            if 告げる && let Some(c) = self.機械たち[i].棚.get_mut(&部屋) {
                let _ = c.on_notice(k, &Notice::Leave { meeting: 部屋 });
            }
        }
    }

    /// **落ち着くまで回す。**見張り → 下ごしらえ（客の部屋だけ）を、何周か。
    fn 落ち着くまで(&mut self, 周: usize) {
        for _ in 0..周 {
            for i in 0..self.機械たち.len() {
                self.見張り(i);
            }
            for i in 0..self.機械たち.len() {
                let 客の部屋: Vec<MeetingId> = self.機械たち[i]
                    .棚
                    .keys()
                    .copied()
                    .filter(|id| {
                        self.機械たち[i]
                            .主催たち
                            .get(id)
                            .is_some_and(|h| *h != self.機械たち[i].鍵)
                    })
                    .collect();
                for 部屋 in 客の部屋 {
                    self.下ごしらえ(i, 部屋);
                }
            }
        }
    }

    /// **食い違い**：客が「主催と同じ部屋に居る」と思っているのに、主催の名簿に客が居ない、
    /// または主催が起きていて部屋も在るのに、客が戻る先を持ったまま入れていない。
    fn 食い違い(&self) -> Vec<String> {
        let mut 並び = Vec::new();
        for g in self.機械たち.iter().filter(|m| m.起きている) {
            for (部屋, c) in &g.棚 {
                let Some(主催の鍵) = g.主催たち.get(部屋).copied() else {
                    continue;
                };
                if 主催の鍵 == g.鍵 {
                    continue;
                }
                let h = &self.機械たち[self.番号(主催の鍵)];
                let 客は居ると思う = c.members().contains(&主催の鍵);
                let 主催の名簿に居る = h.起きている && h.居ると思っている(*部屋, g.鍵);
                if 客は居ると思う && !主催の名簿に居る {
                    並び.push(format!(
                        "{} は部屋 {} に居るつもりだが、主催の名簿に居ない",
                        名(g),
                        頭(*部屋)
                    ));
                }
                // **客の名簿は、主催の名簿と同じ顔ぶれであること**（0.1.39・`roster_sync`）。
                // 違うと、見出しの人数にも届く先にも出ない相手から発言が届く
                if let Some(hc) = h.棚.get(部屋).filter(|_| h.起きている) {
                    let mut 客の = c.members().to_vec();
                    let mut 主催の = hc.members().to_vec();
                    客の.sort_by_key(|k| k.to_bytes());
                    主催の.sort_by_key(|k| k.to_bytes());
                    if 客の != 主催の {
                        並び.push(format!(
                            "{} の部屋 {} の名簿（{} 人）が、主催の名簿（{} 人）と違う",
                            名(g),
                            頭(*部屋),
                            客の.len(),
                            主催の.len()
                        ));
                    }
                }
            }
            for (部屋, 主催の鍵) in &g.帰り道 {
                let h = &self.機械たち[self.番号(*主催の鍵)];
                if h.起きている
                    && h.棚.contains_key(部屋)
                    && !h.居ると思っている(*部屋, g.鍵)
                {
                    並び.push(format!("{} は部屋 {} に戻れていない", 名(g), 頭(*部屋)));
                }
            }
        }
        並び.extend(self.主催だけが居ると思う());
        並び
    }

    /// **主催は名簿に入れているのに、客はその部屋を持っていない**（12-23・主催の側からは見えなかった）。
    fn 主催だけが居ると思う(&self) -> Vec<String> {
        let mut 並び = Vec::new();
        for h in self.機械たち.iter().filter(|m| m.起きている) {
            for 部屋 in h.主催している部屋() {
                for k in h.棚[&部屋].members() {
                    let g = &self.機械たち[self.番号(*k)];
                    if *k != h.鍵 && g.起きている && !g.棚.contains_key(&部屋) {
                        並び.push(format!(
                            "主催 {} は {} を部屋 {} の名簿に入れているが、{} はその部屋に居ない",
                            名(h),
                            名(g),
                            頭(部屋),
                            名(g)
                        ));
                    }
                }
            }
        }
        並び
    }

    fn 部屋の数(&self) -> usize {
        self.機械たち.iter().map(|m| m.棚.len()).sum()
    }
}

fn 名(m: &機械) -> String {
    crate::短く(&crate::key_to_string(m.鍵))
}

fn 頭(id: MeetingId) -> String {
    crate::短く(&id.to_string())
}

/// 0 番が主催、ほかが鍵なしで入った客（知り合い）の網。
fn 主催と客(客の数: u8) -> 網 {
    let mut 網 = 網::new(客の数 + 1);
    for i in 0..網.機械たち.len() {
        網.起動(i);
    }
    let 主催の鍵 = 網.機械たち[0].鍵;
    for g in 1..網.機械たち.len() {
        let 客の鍵 = 網.機械たち[g].鍵;
        網.機械たち[0].戸口.insert(客の鍵);
        網.機械たち[g].戸口.insert(主催の鍵);
        網.叩く(g, 0).unwrap();
    }
    網
}

#[test]
fn 客どうしが直接つながれなくても_名簿は主催と同じになる() {
    // 10-23、網を越えて直接つながれない相手が、発言は主催ごしに届くのに
    // 見出しの人数にも届く先にも出なかった（2 台で報告）
    let 網 = 主催と客(2);
    assert!(!網.繋がっている(1, 2), "客どうしは直接つながっていない前提");
    assert_eq!(網.食い違い(), Vec::<String>::new());
}

#[test]
fn 入ったばかりなら_食い違いは無い() {
    let 網 = 主催と客(2);
    assert_eq!(網.食い違い(), Vec::<String>::new());
}

#[test]
fn 主催が上がり直しても_客は自分で戻る() {
    // 0.1.35〜0.1.36。10-23 に mac mini（主催）と ZenBook（客）で実測した形
    let mut 網 = 主催と客(2);
    let 前の数 = 網.部屋の数();
    網.落とす(0, true);
    網.起動(0);
    網.落ち着くまで(3);
    assert_eq!(網.食い違い(), Vec::<String>::new());
    assert_eq!(網.部屋の数(), 前の数, "部屋が増えも減りもしない");
}

#[test]
fn 主催が上がり直しても_戻ってきた客は最初の知らせで名簿へ戻り_居ないと告げられない() {
    // 12-02。主催が上がり直したあと、戻ってきたゲストに「居ない」と告げ、
    // ゲストが入り直すまで 100〜125 秒、元のルームへ送れなかった
    let mut 網 = 主催と客(2);
    let 部屋 = 網.機械たち[0].自分の部屋.unwrap();
    網.落とす(0, false); // 客は切れたことに気づく前に、線を張り直す
    網.起動(0);
    assert_eq!(網.機械たち[0].棚[&部屋].members().len(), 1, "名簿は空で始まる");
    for g in 1..=2 {
        網.線をつなぎ直す(g, 0);
        網.下ごしらえ(g, 部屋);
    }
    assert_eq!(網.告げた, 0, "控えに居る客へ「居ない」と告げない");
    assert_eq!(
        網.機械たち[0].棚[&部屋].members().len(),
        3,
        "最初の知らせで 2 人とも戻る"
    );
    assert_eq!(網.食い違い(), Vec::<String>::new());
}

#[test]
fn 主催が上がり直しても_戻る途中の客を_先に戻った客へ退室と見せない() {
    // 12-16。主催が上がり直したあと、先に戻った客へ「いま戻っている人だけ」の名簿を配り、
    // 客の画面に、まだ戻る途中の 3 台が「ルームを出ました」と出た（数十秒後に入室と出直した）
    let mut 網 = 主催と客(3);
    let 部屋 = 網.機械たち[0].自分の部屋.unwrap();
    // 控えには、線が切れたまま戻らない相手も残っている（mac mini の主催で 7 人のうち 1 人）。その相手は名簿に入れない
    let 幽霊 = 鍵(99);
    網.機械たち[0].控えた名簿.get_mut(&部屋).unwrap().insert(幽霊);
    網.落とす(0, false);
    網.起動(0);
    for g in 1..=2 {
        網.線をつなぎ直す(g, 0);
        網.下ごしらえ(g, 部屋);
    }
    assert_eq!(
        網.退室と見えた,
        Vec::new(),
        "戻る途中の客 3 を、客 1 に出たと見せない"
    );
    assert!(
        !網.機械たち[1].居ると思っている(部屋, 幽霊),
        "控えにだけ居る相手を、客に入室と見せない"
    );
    // 客 3 が戻らないまま猶予が明けたら、そこで初めて出たと見える
    網.猶予が明ける(0);
    let 客3 = 網.機械たち[3].鍵;
    assert!(
        網.退室と見えた.contains(&(1, 客3)),
        "{:?}",
        網.退室と見えた.len()
    );
    assert!(!網.機械たち[1].居ると思っている(部屋, 客3));
}

#[test]
fn 外した客は_主催が上がり直しても名簿へ戻らない() {
    let mut 網 = 主催と客(2);
    let 部屋 = 網.機械たち[0].自分の部屋.unwrap();
    // 「居ない」が客に届かなかった形（客はまだ居るつもり）
    網.外す(0, 部屋, 1, false);
    網.落とす(0, false);
    網.起動(0);
    網.線をつなぎ直す(1, 0);
    網.線をつなぎ直す(2, 0);
    網.下ごしらえ(1, 部屋);
    網.下ごしらえ(2, 部屋);
    let 主催の名簿 = 網.機械たち[0].棚[&部屋].members().to_vec();
    assert!(!主催の名簿.contains(&網.機械たち[1].鍵), "外した客は戻さない");
    assert!(主催の名簿.contains(&網.機械たち[2].鍵), "外していない客は戻る");
    assert_eq!(網.告げた, 1, "外した客にだけ「居ない」と告げる");
}

#[test]
fn 外した客が鍵で入り直しても_主催の名簿へ戻らない() {
    // 12-02。room_kick は「外しました」と返したのに、客が鍵（割符）で入り直して Join を送り、
    // 主催がそのまま名簿へ戻していた（名簿が変わっていないように見えた）
    let mut 網 = 主催と客(2);
    let 部屋 = 網.機械たち[0].自分の部屋.unwrap();
    網.外す(0, 部屋, 1, true);
    網.鍵で入り直す(1, 0, 部屋);
    let 主催の名簿 = 網.機械たち[0].棚[&部屋].members().to_vec();
    assert!(!主催の名簿.contains(&網.機械たち[1].鍵), "外した客は名簿へ戻さない");
    assert!(主催の名簿.contains(&網.機械たち[2].鍵), "ほかの客はそのまま");
}

#[test]
fn 外された客は部屋を畳み_見張りが戻らない() {
    // 12-02。外された客の画面に部屋が残り、見張りが入り直し続けた
    let mut 網 = 主催と客(2);
    let 部屋 = 網.機械たち[0].自分の部屋.unwrap();
    網.外す(0, 部屋, 1, true);
    assert!(!網.機械たち[1].棚.contains_key(&部屋), "外された客は部屋を畳む");
    assert!(
        !網.機械たち[1].帰り道.iter().any(|(id, _)| *id == 部屋),
        "帰り道も忘れる"
    );
    網.落ち着くまで(3);
    assert!(!網.機械たち[1].棚.contains_key(&部屋), "見張りが戻らない");
    let 主催の名簿 = 網.機械たち[0].棚[&部屋].members().to_vec();
    assert!(!主催の名簿.contains(&網.機械たち[1].鍵));
    assert!(主催の名簿.contains(&網.機械たち[2].鍵));
}

#[test]
fn 主催が上がり直してすぐ別の用事で繋ぎ直しても_取り残されない() {
    // 0.1.37。10-23、mac air は mac mini（主催）の部屋に「居るつもり」のまま取り残された。
    // mac mini が上がり直してすぐ、mac air の部屋の用事で mac air を叩いたので、
    // mac air は線が切れたことに気づかず、名簿から mac mini を外さなかった
    let mut 網 = 主催と客(1);
    // 客（1）も部屋を持ち、主催（0）はそこへ客として入っている
    網.叩く(0, 1).unwrap();
    網.落とす(0, false); // 客は切れたことに気づかない
    網.起動(0);
    網.落ち着くまで(4);
    assert_eq!(網.食い違い(), Vec::<String>::new());
}

#[test]
fn 主催の居ない部屋は_見切って叩き合いをやめ_部屋を増やさない() {
    // 0.1.37。0.1.32 の取り違えで、2 台が互いに「主催は相手」と覚えた部屋が残っていた
    let mut 網 = 網::new(2);
    網.起動(0);
    網.起動(1);
    let (a, b) = (網.機械たち[0].鍵, 網.機械たち[1].鍵);
    網.機械たち[0].戸口.insert(b);
    網.機械たち[1].戸口.insert(a);
    let 幽霊 = Conference::host(a, 定員).unwrap().id();
    // 起動し直したあとの形：部屋は覚えておらず、帰り道（`rejoin.tsv`）にだけ残っている
    for (自分, 相手) in [(0, b), (1, a)] {
        網.機械たち[自分].帰り道.push((幽霊, 相手));
    }
    // 本番で 10 分おきに叩き合ったのは、叩くたびに線が閉じたから。線を閉じながら回す
    for _ in 0..6 {
        網.落ち着くまで(1);
        網.線を閉じる(0, 1);
    }
    assert!(
        網.機械たち
            .iter()
            .all(|m| !m.帰り道.iter().any(|(id, _)| *id == 幽霊)),
        "どちらも見切る"
    );
    assert!(
        網.機械たち.iter().all(|m| !m.棚.contains_key(&幽霊)),
        "幽霊の部屋は畳まれる"
    );
    assert!(
        網.部屋の数() <= 4,
        "叩くたびに部屋が増えない（{} 室）",
        網.部屋の数()
    );
}

#[test]
fn 客として他人の部屋を見ていても_呼ばれたら自分の部屋へ招く() {
    // 0.1.35 / 0.1.37。見ている部屋へ招くと、その部屋の主催の知らない所で部屋が割れた
    let mut 網 = 主催と客(1); // 1 は 0 の部屋の客
    let x = 網.機械たち[1]
        .棚
        .keys()
        .copied()
        .find(|id| 網.機械たち[1].主催たち[id] != 網.機械たち[1].鍵)
        .unwrap();
    網.機械たち[1].見ている = Some(x);
    // 2 台目の知り合い（2）が 1 を鍵なしで呼ぶ
    網.機械たち.push(機械::new(3));
    網.起動(2);
    let (k1, k2) = (網.機械たち[1].鍵, 網.機械たち[2].鍵);
    網.機械たち[1].戸口.insert(k2);
    網.機械たち[2].戸口.insert(k1);
    let 招かれた = 網.叩く(2, 1).unwrap();
    assert_ne!(招かれた, x, "他人の部屋へは招かない");
    assert_eq!(網.食い違い(), Vec::<String>::new());
}

#[test]
fn 主催が部屋を2つ持ったまま上がり直しても_2つとも同じidで戻り_客が自分で戻る() {
    // 11-10。主催が「自分の部屋」と、［招く］で建てたもう 1 つの部屋を持ったまま更新したら、
    // もう 1 つの部屋が消え、そこに居た外の客は戻れなかった（置き場所に id が 1 つしか無い）
    let mut 網 = 網::new(3);
    for i in 0..3 {
        網.起動(i);
    }
    let 主催の鍵 = 網.機械たち[0].鍵;
    for g in 1..3 {
        let 客の鍵 = 網.機械たち[g].鍵;
        網.機械たち[0].戸口.insert(客の鍵);
        網.機械たち[g].戸口.insert(主催の鍵);
    }
    let 自分の部屋 = 網.叩く(1, 0).unwrap();
    let もう1つ = 網.部屋を建てる(0);
    assert_eq!(網.叩く(2, 0), Some(もう1つ), "2 人目は、主催が見ているもう 1 つの部屋へ");
    assert_ne!(自分の部屋, もう1つ);

    網.落とす(0, true);
    網.起動(0);
    網.落ち着くまで(3);

    let 主催の棚: Vec<MeetingId> = 網.機械たち[0].棚.keys().copied().collect();
    assert!(主催の棚.contains(&自分の部屋), "自分の部屋は同じ id で戻る");
    assert!(主催の棚.contains(&もう1つ), "もう 1 つの部屋も同じ id で戻る（{主催の棚:?}）");
    assert!(網.機械たち[0].居ると思っている(もう1つ, 網.機械たち[2].鍵), "外の客が自分で戻る");
    assert!(網.機械たち[2].居ると思っている(もう1つ, 主催の鍵));
    assert_eq!(網.食い違い(), Vec::<String>::new());
}

fn 名々(並び: &[&str]) -> Vec<String> {
    並び.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn 客が決めた組は主催が配り直し_ほかの客にも同じ組が見える() {
    // 12-02。クラスの部屋で `@男子` `@女子` と呼びたい。組は誰が決めてもよく、主催が配る
    let mut 網 = 主催と客(2);
    let 部屋 = 網.機械たち[0].見ている.unwrap();
    assert!(!網.繋がっている(1, 2), "客どうしは直接つながっていない前提");
    網.組を決める(1, 部屋, "男子", &名々(&["たろう", "じろう"]));
    for i in 0..3 {
        assert_eq!(
            網.機械たち[i].組_(部屋, "男子"),
            Some(名々(&["たろう", "じろう"])),
            "{i} 番にも同じ組"
        );
    }
    // 消すのも同じ道（面々が空）
    網.組を決める(2, 部屋, "男子", &[]);
    for i in 0..3 {
        assert_eq!(網.機械たち[i].組_(部屋, "男子"), None, "{i} 番からも消える");
    }
}

#[test]
fn あとから入った客にも_主催がいまの組を渡し_主催が上がり直しても組は残る() {
    let mut 網 = 主催と客(1);
    let 部屋 = 網.機械たち[0].見ている.unwrap();
    網.組を決める(0, 部屋, "女子", &名々(&["はなこ"]));
    // 主催が上がり直す（版を上げるなど）。組は置き場所にあるので消えない
    網.落とす(0, true);
    網.起動(0);
    網.落ち着くまで(3);
    assert_eq!(網.機械たち[0].組_(部屋, "女子"), Some(名々(&["はなこ"])));
    // あとから入った客にも渡る
    let mut 増えた = 網::new(3);
    std::mem::swap(&mut 増えた.機械たち[0], &mut 網.機械たち[0]);
    std::mem::swap(&mut 増えた.機械たち[1], &mut 網.機械たち[1]);
    増えた.線 = 網.線.clone();
    増えた.起動(2);
    let (主催の鍵, 新しい客) = (増えた.機械たち[0].鍵, 増えた.機械たち[2].鍵);
    増えた.機械たち[0].戸口.insert(新しい客);
    増えた.機械たち[2].戸口.insert(主催の鍵);
    assert_eq!(増えた.叩く(2, 0), Some(部屋));
    assert_eq!(
        増えた.機械たち[2].組_(部屋, "女子"),
        Some(名々(&["はなこ"]))
    );
}

#[test]
fn 部屋を畳むと_その部屋の組も消える() {
    let mut 網 = 主催と客(1);
    let 部屋 = 網.機械たち[0].見ている.unwrap();
    網.組を決める(0, 部屋, "男子", &名々(&["たろう"]));
    assert!(網.機械たち[1].組_(部屋, "男子").is_some());
    網.畳む(1, 部屋);
    assert_eq!(
        網.機械たち[1].組_(部屋, "男子"),
        None,
        "抜けた部屋の組を持ち続けない"
    );
}

#[test]
fn 主催でも決めた本人でもない相手が配った組は受けない() {
    let mut 網 = 主催と客(2);
    let 部屋 = 網.機械たち[0].見ている.unwrap();
    // 客 2 が、客 1 の名を騙って主催へ送る（経路の相手は客 2）
    let 騙り = 網.機械たち[1].鍵;
    網.組が届く(0, 2, 騙り, 部屋, "男子", &名々(&["じろう"]));
    assert_eq!(網.機械たち[0].組_(部屋, "男子"), None);
}

#[test]
#[ignore = "調べるときだけ"]
fn 調べ_取り残し() {
    let mut 網 = 主催と客(1);
    let 見せる = |網: &網, 段: &str| {
        eprintln!("── {段}");
        for m in &網.機械たち {
            for (id, c) in &m.棚 {
                let 主催 = m
                    .主催たち
                    .get(id)
                    .map(|k| crate::短く(&crate::key_to_string(*k)))
                    .unwrap_or_default();
                let 面々: Vec<String> = c
                    .members()
                    .iter()
                    .map(|k| crate::短く(&crate::key_to_string(*k)))
                    .collect();
                eprintln!(
                    "  {} 部屋 {} 主催 {} 名簿 {:?} 見ている {:?}",
                    名(m),
                    頭(*id),
                    主催,
                    面々,
                    m.見ている.map(頭)
                );
            }
            eprintln!(
                "  {} 帰り道 {:?}",
                名(m),
                m.帰り道.iter().map(|(i, _)| 頭(*i)).collect::<Vec<_>>()
            );
        }
        eprintln!("  線 {:?}", 網.線);
    };
    網.叩く(0, 1).unwrap();
    見せる(&網, "叩いたあと");
    網.落とす(0, false);
    網.起動(0);
    見せる(&網, "上がり直したあと");
    for n in 0..4 {
        網.落ち着くまで(1);
        見せる(&網, &format!("{n} 周"));
    }
}

// ── 部屋の使い道（0.1.69） ──

#[test]
fn 主催が書いた使い道は客みんなに届き_客は書けない() {
    let mut 網 = 主催と客(2);
    let 部屋 = 網.機械たち[0].見ている.unwrap();
    assert!(網.使い道を書く(0, 部屋, "朝の報告はここへ\r\n- お客の名前は書かない"));
    for i in 0..3 {
        assert_eq!(
            網.機械たち[i].使い道.get(&部屋).map(String::as_str),
            Some("朝の報告はここへ\n- お客の名前は書かない"),
            "{i} 番にも同じ文"
        );
    }
    // 客は書けない（ほかの人の席の振る舞いを変えられない）
    assert!(!網.使い道を書く(1, 部屋, "雑談の部屋"));
    // 客が主催へ送りつけても、主催もほかの客も受けない
    網.使い道が届く(0, 1, 部屋, "雑談の部屋");
    網.使い道が届く(2, 1, 部屋, "雑談の部屋");
    for i in 0..3 {
        assert_eq!(
            網.機械たち[i].使い道.get(&部屋).map(String::as_str),
            Some("朝の報告はここへ\n- お客の名前は書かない"),
            "{i} 番は主催の文のまま"
        );
    }
    // 外すのも同じ道
    assert!(網.使い道を書く(0, 部屋, "  "));
    for i in 0..3 {
        assert_eq!(網.機械たち[i].使い道.get(&部屋), None, "{i} 番からも外れる");
    }
}

#[test]
fn あとから入った客にも_主催がいまの使い道を渡し_畳むと消える() {
    let mut 網 = 主催と客(1);
    let 部屋 = 網.機械たち[0].見ている.unwrap();
    assert!(網.使い道を書く(0, 部屋, "見積の部屋"));
    // 主催が上がり直す（版を上げるなど）。使い道は置き場所にあるので消えない
    網.落とす(0, true);
    網.起動(0);
    網.落ち着くまで(3);
    assert_eq!(
        網.機械たち[0].使い道.get(&部屋).map(String::as_str),
        Some("見積の部屋")
    );
    let mut 増えた = 網::new(3);
    std::mem::swap(&mut 増えた.機械たち[0], &mut 網.機械たち[0]);
    std::mem::swap(&mut 増えた.機械たち[1], &mut 網.機械たち[1]);
    増えた.線 = 網.線.clone();
    増えた.起動(2);
    let (主催の鍵, 新しい客) = (増えた.機械たち[0].鍵, 増えた.機械たち[2].鍵);
    増えた.機械たち[0].戸口.insert(新しい客);
    増えた.機械たち[2].戸口.insert(主催の鍵);
    assert_eq!(増えた.叩く(2, 0), Some(部屋));
    assert_eq!(
        増えた.機械たち[2].使い道.get(&部屋).map(String::as_str),
        Some("見積の部屋")
    );
    増えた.畳む(2, 部屋);
    assert_eq!(増えた.機械たち[2].使い道.get(&部屋), None, "抜けた部屋の使い道を持ち続けない");
}

/// 12-23 の形：主催（0）の部屋に客（1）が入り、客も部屋を持って主催がそこへ入っている。
/// 客が上げ直し、主催が客の部屋へ戻るために線を張り直す。客から主催への叩きは届かない。
fn 客が上げ直し_主催が別の部屋の用事で線を張り直す(主催が名簿を返す: bool) -> (網, MeetingId) {
    let mut 網 = 主催と客(1);
    網.戻した本人へ名簿を返す = 主催が名簿を返す;
    let 主催の部屋 = 網.機械たち[0].自分の部屋.unwrap();
    網.叩く(0, 1).unwrap(); // 主催は、客の部屋の客でもある
    網.届かない.insert((1, 0));
    網.落とす(1, true);
    網.起動(1);
    網.落ち着くまで(4);
    (網, 主催の部屋)
}

#[test]
fn 客が上げ直したあと_主催が名簿へ戻したなら_客もその部屋に入る() {
    let (網, 部屋) = 客が上げ直し_主催が別の部屋の用事で線を張り直す(true);
    assert!(網.機械たち[1].棚.contains_key(&部屋), "客は主催の名簿で部屋に入る");
    assert_eq!(網.食い違い(), Vec::<String>::new());
}

#[test]
fn 主催が名簿を返さない古い版でも_主催が話せば客は張られた線で入る() {
    let (mut 網, 部屋) = 客が上げ直し_主催が別の部屋の用事で線を張り直す(false);
    assert_eq!(
        網.主催だけが居ると思う().len(),
        1,
        "古い主催は戻したつもり、客は居ない（12-23 の食い違い）"
    );
    網.主催が話す(0, 部屋);
    assert!(網.機械たち[1].棚.contains_key(&部屋));
    assert_eq!(網.食い違い(), Vec::<String>::new());
}

