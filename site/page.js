// **版と落とす先を、Releases から読む。**日本語と英語のページで共有する。
// 書き換え忘れで古い版を配らないため、ここは手で書かない。
// 読めないときは Releases のページへ落とす（リンクは HTML 側で既にそこを指している）。
// 画面に出す文言は、ページの <script id="page-text"> から読む（ページごとに言葉だけが違う）。
(async () => {
  const 文言 = JSON.parse(document.getElementById('page-text').textContent);
  const 差す = (型, 値) => 型.replace('{tag}', 値.tag).replace('{date}', 値.date);
  const 置く = (id, 文) => {
    const 所 = document.getElementById(id);
    if (所) 所.textContent = 文;
  };
  // **開いた人の OS を見て、最初の 1 画面のボタンを 1 つにする**（ほかの OS は下の一覧へ）。
  // 分からない・スマホなら、ダウンロードの節へ送る
  const 見る = navigator.userAgent || '';
  const OS = /iPhone|iPad|Android/i.test(見る) ? 'mobile' : /Mac/i.test(見る) ? 'mac' : /Windows/i.test(見る) ? 'win' : 'other';
  let ARM = false;
  try {
    if (OS === 'win' && navigator.userAgentData && navigator.userAgentData.getHighEntropyValues) {
      const 値 = await navigator.userAgentData.getHighEntropyValues(['architecture']);
      ARM = 値.architecture === 'arm';
    }
  } catch {
    // 分からなければ x64 として出す（ARM64 は下の一覧に並んでいる）
  }
  const 主 = document.getElementById('cta-main');
  const 添え = document.getElementById('cta-note');
  if (OS === 'mac') {
    主.textContent = 文言.mac;
    添え.textContent = 文言.macNote;
  } else if (OS === 'win') {
    主.textContent = ARM ? 文言.winArm : 文言.win;
    添え.textContent = ARM ? 文言.winArmNote : 文言.winNote;
  } else if (OS === 'mobile') {
    主.textContent = 文言.mobile;
    添え.textContent = 文言.mobileNote;
  }
  try {
    // **一覧から新しいものを取る。**
    // `releases/latest` は先出し版（prerelease）を返さない ——
    // 2026-09-11 に 404 を踏んだ。札は付けないことにしたが、
    // **過去の版には付いている**ので、ここは一覧から取る形を残す
    const 返り = await fetch('https://api.github.com/repos/meta-taro/warifu/releases?per_page=10');
    if (!返り.ok) throw new Error(String(返り.status));
    const 並び = await 返り.json();
    const 版 = (Array.isArray(並び) ? 並び : []).find((x) => !x.draft);
    if (!版) throw new Error('版が無い');
    const 日 = new Date(版.published_at);
    const 日付 = `${日.getFullYear()}-${String(日.getMonth() + 1).padStart(2, '0')}-${String(日.getDate()).padStart(2, '0')}`;
    置く('ver', 差す(文言.ver, { tag: 版.tag_name, date: 日付 }));
    置く('when', 差す(文言.when, { tag: 版.tag_name, date: 日付 }));
    const 探す = (合う) => (版.assets || []).find(合う);
    const 当てる = (リンク, 大きさ, 物) => {
      if (!物) return null;
      const a = document.getElementById(リンク);
      if (a) a.href = 物.browser_download_url;
      const mb = (物.size / 1024 / 1024).toFixed(1);
      置く(大きさ, `${物.name} · ${mb} MB`);
      return 物;
    };
    const mac = 当てる('dl-mac', 'size-mac', 探す((x) => x.name.endsWith('.dmg')));
    // **NSIS を先に出す。**`.msi` は機械ぜんぶに入れる形なので、
    // 管理者権限が無いと Error 1925 で止まる（2026-09-12・実機で止まった）
    // **x64 と ARM64 を名前で分ける。**`-setup.exe` で探すと、名前順で先の ARM64 を
    // x64 の欄に当てていた（2026-10-13・v0.1.21 のページで見つけた。x64 の機械には入らない）
    const win = 当てる('dl-win', 'size-win', 探す((x) => x.name.endsWith('_x64-setup.exe')));
    const arm = 当てる('dl-win-arm', 'size-win-arm', 探す((x) => x.name.endsWith('_arm64-setup.exe')));
    当てる('dl-msi', 'size-msi', 探す((x) => /_x64_[^_]+\.msi$/.test(x.name)));
    当てる('dl-cli', 'size-cli', 探す((x) => x.name === 'warifu'));
    // 最初の 1 画面のボタンを、その OS の物へ直接つなぐ
    const 当てる物 = OS === 'mac' ? mac : OS === 'win' ? (ARM ? arm : win) : null;
    if (当てる物) 主.href = 当てる物.browser_download_url;
  } catch (e) {
    // **黙って古い物を配らない。**読めなかったことを出す（ボタンはダウンロードの節へ送ったまま）
    置く('when', 文言.whenUnknown);
  }
})();
