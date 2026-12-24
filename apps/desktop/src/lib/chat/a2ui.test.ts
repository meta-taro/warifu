import { describe, expect, it } from 'vitest';
import { 押した返し, 部品の囲みか, 部品を読む, 目録の名 } from './a2ui';

const 作る = (components: unknown[]) => ({
  version: '1.0',
  createSurface: { surfaceId: 's1', catalogId: 目録の名, components },
});
const 承認 = [
  { id: 'root', component: 'Column', children: ['q', 'row'] },
  { id: 'q', component: 'Text', text: '架空の変更を入れてよいですか' },
  { id: 'row', component: 'Row', children: ['ok', 'ng'] },
  { id: 'ok_l', component: 'Text', text: 'OK' },
  { id: 'ok', component: 'Button', child: 'ok_l', action: { event: { name: 'approve' } } },
  { id: 'ng_l', component: 'Text', text: '差し戻し' },
  { id: 'ng', component: 'Button', child: 'ng_l', action: { event: { name: 'reject' } } },
];

describe('部品を読む', () => {
  it('a2ui の囲みだけを部品にする', () => {
    expect(部品の囲みか('a2ui')).toBe(true);
    expect(部品の囲みか('chart')).toBe(false);
  });

  it('JSON の配列でも、JSONL でも読む', () => {
    expect(部品を読む(JSON.stringify([作る(承認)]))).toEqual({ 文たち: [作る(承認)], 面: 's1' });
    expect(部品を読む(`${JSON.stringify(作る(承認))}\n`)).toEqual({ 文たち: [作る(承認)], 面: 's1' });
  });

  it('**許していない部品は描かない**（画像・入力欄など）', () => {
    const 出た = 部品を読む(JSON.stringify([作る([{ id: 'root', component: 'Image', url: 'https://example.com/a.png' }])]));
    expect('訳' in 出た && 出た.訳).toContain('Image');
    const 入力 = 部品を読む(JSON.stringify([作る([{ id: 'root', component: 'TextField', label: 'x' }])]));
    expect('訳' in 入力).toBe(true);
  });

  it('**ボタンから画面の関数（URL を開くなど）は呼ばせない**', () => {
    const 出た = 部品を読む(
      JSON.stringify([
        作る([{ id: 'root', component: 'Button', child: 'x', action: { functionCall: { '@call': 'openUrl' } } }]),
      ]),
    );
    expect('訳' in 出た).toBe(true);
  });

  it('割符の目録でない・版が違う・読めないものは、訳を返す', () => {
    expect('訳' in 部品を読む(JSON.stringify([{ ...作る(承認), createSurface: { surfaceId: 's', catalogId: 'other' } }]))).toBe(true);
    expect('訳' in 部品を読む(JSON.stringify([{ ...作る(承認), version: '0.9' }]))).toBe(true);
    expect('訳' in 部品を読む('{')).toBe(true);
    expect('訳' in 部品を読む('')).toBe(true);
  });
});

describe('押した返し', () => {
  it('人が読む 1 行と、席が読む囲みを付ける', () => {
    const 文 = 押した返し({ name: 'approve', 見出し: 'OK', 中身: { name: 'approve', surfaceId: 's1' } });
    expect(文.split('\n')[0]).toBe('［OK］を押しました');
    expect(文).toContain('```a2ui-action\n{"name":"approve","surfaceId":"s1"}\n```');
  });
});
