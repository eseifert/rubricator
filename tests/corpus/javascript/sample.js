#!/usr/bin/env node
// A sample that tries the corners of JavaScript's syntax.
'use strict';

import fs, { readFile as read } from 'node:fs';
export default class Point extends Base {
  #secret = 0x1F;
  static count = 0n;
  constructor(x = 1.5e3, y = .5) {
    super();
    this.x = x;
    this.y = y ?? 0b101;
  }
  get length() { return Math.hypot(this.x, this.y); }
  async *values() { yield* [this.x, this.y]; }
}

/* A block
   comment */
const re = /ab+c\/[a-z]/gi, ratio = 10 / 2 / 1;
let s = `template ${1 + `nested ${x}`} end`;
var t = "double \"quoted\" é", u = 'single \'quoted\'';
const fn = async (a, ...rest) => {
  await Promise.all(rest.map(r => r?.value));
  if (a === undefined || a !== null && typeof a == 'object') return;
  for (const [k, v] of Object.entries(a)) {
    label: while (true) { break label; }
  }
  delete a.b; void 0; new Date() instanceof Date;
  return a ** 2 >>> 1 & ~0;
};
try { throw new Error('x'); } catch { } finally { debugger; }
x = y / z; y = /=/.test(s);
