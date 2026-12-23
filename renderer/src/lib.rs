//! One bounded line per call. The host provides UTF-16 offsets for syntax spans.
const LIMIT: usize = 256;
#[derive(Default, Copy, Clone, Debug, PartialEq)]
#[repr(C)]
struct Glyph {
    code: u32,
    offset: u32,
    col: u32,
    row: u32,
    cells: u32,
}
struct Line {
    text: [u16; LIMIT],
    glyphs: [Glyph; LIMIT],
}

fn layout(text: &[u16], out: &mut [Glyph], tab: u32, wrap: u32, width: u32, rows: u32) -> usize {
    let mut count = 0;
    let mut offset = 0;
    let mut col = 0;
    let mut row = 0;
    let tab = tab.clamp(1, LIMIT as u32);
    for ch in char::decode_utf16(text.iter().copied()) {
        let ch = ch.unwrap_or(char::REPLACEMENT_CHARACTER);
        let cells = match ch {
            '\t' => tab - col % tab,
            '\u{2e80}'..='\u{a4cf}'
            | '\u{ac00}'..='\u{d7a3}'
            | '\u{f900}'..='\u{faff}'
            | '\u{ff01}'..='\u{ff60}'
            | '\u{1f300}'..='\u{1faff}'
            | '\u{20000}'..='\u{3fffd}' => 2,
            _ => 1,
        };
        if wrap > 0
            && col > 0
            && (col >= wrap || (cells == 2 && col + cells > wrap && !ch.is_whitespace()))
        {
            row += 1;
            col = 0;
        }
        if row >= rows || (wrap == 0 && col >= width) {
            break;
        }
        if col < width && !ch.is_whitespace() {
            out[count] = Glyph {
                code: ch as u32,
                offset,
                col,
                row,
                cells,
            };
            count += 1;
        }
        offset += ch.len_utf16() as u32;
        col += cells;
    }
    count
}

// Fixed buffers in the panel's single-threaded Wasm instance. No per-line allocation.
thread_local! {
    static LINE: std::cell::RefCell<Line> = const { std::cell::RefCell::new(Line {
        text: [0;LIMIT], glyphs:[Glyph{code:0,offset:0,col:0,row:0,cells:0};LIMIT]
    }) };
}
#[no_mangle]
pub extern "C" fn input() -> *mut u16 {
    LINE.with_borrow_mut(|l| l.text.as_mut_ptr())
}
#[no_mangle]
pub extern "C" fn output() -> *const u32 {
    LINE.with_borrow(|l| l.glyphs.as_ptr().cast())
}
#[no_mangle]
pub extern "C" fn capacity() -> usize {
    LIMIT
}
#[no_mangle]
pub extern "C" fn render(len: usize, tab: u32, wrap: u32, width: u32, rows: u32) -> usize {
    LINE.with_borrow_mut(|l| {
        layout(
            &l.text[..len.min(LIMIT)],
            &mut l.glyphs,
            tab,
            wrap,
            width,
            rows,
        )
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn glyphs(text: &str, wrap: u32, width: u32, rows: u32) -> Vec<Glyph> {
        let mut out = [Glyph::default(); LIMIT];
        let len = layout(
            &text.encode_utf16().collect::<Vec<_>>(),
            &mut out,
            4,
            wrap,
            width,
            rows,
        );
        out[..len].to_vec()
    }
    #[test]
    fn tabs_and_utf16_offsets() {
        let g = glyphs("a\t😀字b", 4, 5, 3);
        assert_eq!(
            g.iter()
                .map(|x| (x.offset, x.col, x.row, x.cells))
                .collect::<Vec<_>>(),
            [(0, 0, 0, 1), (2, 0, 1, 2), (4, 2, 1, 2), (5, 0, 2, 1)]
        );
    }
    #[test]
    fn clipping_resumes_after_wrap() {
        let g = glyphs("abcd ef", 4, 2, 2);
        assert_eq!(g.iter().map(|x| x.code as u8).collect::<Vec<_>>(), b"abe");
    }
    #[test]
    fn folded_and_wide_lines() {
        assert!(glyphs("folded", 0, 20, 0).is_empty());
        assert_eq!(glyphs("abc字", 4, 10, 1).len(), 3);
        assert_eq!(glyphs("abc字", 4, 10, 2)[3].row, 1);
    }
}
