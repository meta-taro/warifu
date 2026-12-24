// @vitest-environment jsdom
import { afterEach, describe, expect, it } from 'vitest';
import { 空いていれば当てる, 打っている所か } from './idle-focus';

describe('打っている所か', () => {
  afterEach(() => {
    document.body.innerHTML = '';
  });

  it('入力欄・文の欄・書ける要素で打っているなら真', () => {
    document.body.innerHTML = '<input id="a"><textarea id="b"></textarea><div id="c" contenteditable="true"></div>';
    for (const id of ['a', 'b', 'c']) expect(打っている所か(document.getElementById(id))).toBe(true);
  });

  it('何にも当たっていない・ボタンに当たっているなら偽', () => {
    document.body.innerHTML = '<button id="x">押す</button>';
    expect(打っている所か(null)).toBe(false);
    expect(打っている所か(document.body)).toBe(false);
    expect(打っている所か(document.getElementById('x'))).toBe(false);
  });
});

describe('空いていれば当てる', () => {
  afterEach(() => {
    document.body.innerHTML = '';
  });

  it('**打っている人からは奪わない**', () => {
    document.body.innerHTML = '<textarea id="t"></textarea><pre id="p" tabindex="0">本文</pre>';
    const 欄 = document.getElementById('t') as HTMLTextAreaElement;
    欄.focus();
    空いていれば当てる(document.getElementById('p') as HTMLElement);
    expect(document.activeElement).toBe(欄);
  });

  it('何にも当たっていなければ、渡した所へ当てる', () => {
    document.body.innerHTML = '<pre id="p" tabindex="0">本文</pre>';
    const 本文 = document.getElementById('p') as HTMLElement;
    空いていれば当てる(本文);
    expect(document.activeElement).toBe(本文);
  });
});
