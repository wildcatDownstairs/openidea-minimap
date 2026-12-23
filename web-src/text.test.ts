import assert from "node:assert/strict";
import { test } from "node:test";
import { layout, lineForClick, lineForFrameTop, rows } from "./layout.ts";

test("文字模式下点击和拖动用同一行高", () => {
  const v = { firstLine: 3, lastLine: 7, lineCount: 20, scrollTop: 60, clientHeight: 80, scrollHeight: 400 };
  const map = rows(v.lineCount);
  const m = layout(v, 300, map, 7);
  assert.equal(m.frameTop, 21);
  assert.equal(lineForClick(m, v, 70, map, 7), 8);
  assert.equal(lineForFrameTop(m, v, 35, map, 7), 5);
});
