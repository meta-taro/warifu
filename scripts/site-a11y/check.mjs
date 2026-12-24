// 配布ページ（site/）を本物の Chrome で開き、axe-core で WCAG 2.0 / 2.1 / 2.2 の A・AA と best-practice を見る。
//
//     pnpm --dir scripts/site-a11y install --frozen-lockfile
//     node scripts/site-a11y/check.mjs
//
// 日本語と英語の頁を、明るい色・暗い色、幅 1280・320 の 8 通りで開く。
// critical か serious が 1 件でもあるか、幅 320 で横にはみ出したら 1 で終わる。
//
// Chrome は CHROME に道を書くか、よくある置き場所から探す（Linux の CI には google-chrome が入っている）。
// **外へは 1 本も出さない。**解析（GA4）と版の問い合わせ（GitHub の API）も止める —— CI から解析の数を汚さないため。
// 版が読めないときの形（Releases へのリンク）で見ることになるが、それも利用者が実際に見うる形の 1 つである。

import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import puppeteer from 'puppeteer-core';

const require = createRequire(import.meta.url);
const HERE = path.dirname(fileURLToPath(import.meta.url));
const SITE = path.resolve(HERE, '../../site');
const AXE = fs.readFileSync(require.resolve('axe-core/axe.min.js'), 'utf8');
const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'];
const STOP = new Set(['critical', 'serious']);
const PAGES = ['/', '/en/'];
const SCHEMES = ['light', 'dark'];
const WIDTHS = [1280, 320];
// Ubuntu 24 の CI は、Chrome の砂場に要る user namespace を止めている。開くのは手元の site/ だけで、外へは出ないので、CI でだけ外す
const SANDBOXLESS = process.env.CI ? ['--no-sandbox'] : [];

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.json': 'application/json',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.xml': 'application/xml',
  '.txt': 'text/plain; charset=utf-8',
};

function chromePath() {
  const tries = [
    process.env.CHROME,
    '/usr/bin/google-chrome',
    '/usr/bin/google-chrome-stable',
    '/usr/bin/chromium',
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  ];
  const found = tries.find((p) => p && fs.existsSync(p));
  if (!found) throw new Error('Chrome が見つからない。CHROME に道を書いてください');
  return found;
}

// site/ をそのまま出す。Pages と同じく、フォルダの道には index.html を返す
function serve() {
  const server = http.createServer((req, res) => {
    const url = new URL(req.url, 'http://localhost');
    let file = path.join(SITE, decodeURIComponent(url.pathname));
    if (!file.startsWith(SITE)) {
      res.writeHead(403).end();
      return;
    }
    if (fs.existsSync(file) && fs.statSync(file).isDirectory()) file = path.join(file, 'index.html');
    if (!fs.existsSync(file)) {
      res.writeHead(404).end();
      return;
    }
    res.writeHead(200, { 'content-type': TYPES[path.extname(file)] ?? 'application/octet-stream' });
    fs.createReadStream(file).pipe(res);
  });
  return new Promise((ok) => server.listen(0, '127.0.0.1', () => ok(server)));
}

async function look(browser, origin, page, scheme, width) {
  const tab = await browser.newPage();
  await tab.setRequestInterception(true);
  tab.on('request', (r) => (r.url().startsWith(origin) ? r.continue() : r.abort()));
  await tab.setViewport({ width, height: 900 });
  await tab.emulateMediaFeatures([{ name: 'prefers-color-scheme', value: scheme }]);
  await tab.goto(origin + page, { waitUntil: 'networkidle0' });
  await tab.evaluate(AXE);
  const result = await tab.evaluate((tags) => axe.run(document, { runOnly: { type: 'tag', values: tags } }), TAGS);
  const wide = await tab.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  await tab.close();
  return { result, wide };
}

function report(name, { result, wide }) {
  const count = { critical: 0, serious: 0, moderate: 0, minor: 0 };
  for (const v of result.violations) count[v.impact] = (count[v.impact] ?? 0) + v.nodes.length;
  const bad = result.violations.filter((v) => STOP.has(v.impact));
  const line = `${name}: critical ${count.critical} / serious ${count.serious} / moderate ${count.moderate} / minor ${count.minor}`;
  console.log(wide > 0 ? `${line} / 横にはみ出し ${wide}px` : line);
  for (const v of result.violations) {
    console.log(`  - [${v.impact}] ${v.id}（${v.nodes.length}）${v.help}`);
    for (const n of v.nodes.slice(0, 3)) console.log(`      ${n.target.join(' ')}`);
  }
  return bad.length > 0 || wide > 0;
}

async function main() {
  const server = await serve();
  const origin = `http://127.0.0.1:${server.address().port}`;
  const browser = await puppeteer.launch({ executablePath: chromePath(), headless: true, args: SANDBOXLESS });
  let failed = 0;
  try {
    for (const page of PAGES) {
      for (const scheme of SCHEMES) {
        for (const width of WIDTHS) {
          const got = await look(browser, origin, page, scheme, width);
          if (report(`${page} ${scheme} ${width}`, got)) failed += 1;
        }
      }
    }
  } finally {
    await browser.close();
    server.close();
  }
  if (failed) {
    console.log(`\n配布ページのアクセシビリティ: ${failed} 通りで critical・serious か、横のはみ出しがあります`);
    return 1;
  }
  console.log('\n配布ページのアクセシビリティ: critical・serious 0、横のはみ出し 0（8 通り）');
  return 0;
}

process.exit(await main());
