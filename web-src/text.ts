import init from "../renderer/target/wasm32-unknown-unknown/release/minimap_text.wasm?init";
import type { HighlightSpan } from "./openidea.ts";

interface Renderer {
  memory: WebAssembly.Memory;
  capacity(): number;
  input(): number;
  output(): number;
  render(len: number, tab: number, wrap: number, width: number, rows: number): number;
}

// 面板只负责传入 UTF-16 数据、取语法色、调用 Canvas。Rust 返回固定大小的字形记录。
export async function loadText() {
  const wasm = (await init()).exports as unknown as Renderer;
  const input = new Uint16Array(wasm.memory.buffer, wasm.input(), wasm.capacity());
  const output = new Uint32Array(wasm.memory.buffer, wasm.output(), wasm.capacity() * 5);
  return function paintText(
    text: string, tab: number, spans: HighlightSpan[], wrap: number, width: number, rows: number,
    paint: (glyph: string, column: number, row: number, cells: number, color?: string) => void,
  ) {
    const len = Math.min(text.length, input.length);
    for (let i = 0; i < len; i++) input[i] = text.charCodeAt(i);
    const count = wasm.render(len, tab, wrap, width, rows);
    let span = 0;
    for (let i = 0; i < count * 5; i += 5) {
      const offset = output[i + 1]!;
      while (span < spans.length && spans[span]!.to <= offset) span++;
      const s = spans[span];
      paint(String.fromCodePoint(output[i]!), output[i + 2]!, output[i + 3]!, output[i + 4]!,
        s && s.from <= offset ? s.color : undefined);
    }
  };
}
