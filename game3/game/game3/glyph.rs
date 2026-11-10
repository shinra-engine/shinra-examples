//! Dialogue furniture and text: the box panel (`Sprite.kind == 1`, one row)
//! and the revealed glyphs of the current line (`kind == 2`, one row per
//! character), appended after the cast rows in the same `POOL_SPRITES`
//! column `cast.rs` already writes.
//!
//! Private to `game/game3.rs`, like `cast.rs`. Rewritten every tick for the
//! same reason: nothing here survives a hot-swap, and the revealed prefix
//! changes every frame the typewriter runs.

use crate::*;

/// Fractions of the view half-extent `game/game3.rs` sets at `view.half_w`/
/// `half_h` (1.6/0.9, fixed and never changed after frame 0), so the panel's
/// world-space bounds fold into constants here instead of reading `View`
/// back. Same fractions the deleted `box.fs.wgsl` laid the panel out with.
const VIEW_HALF_W: f32 = 1.6;
const VIEW_HALF_H: f32 = 0.9;
const BOX_BOTTOM: f32 = 0.62;
const BOX_HALF_W: f32 = 0.90;
const BOX_HALF_H: f32 = 0.26;

const PANEL_HALF_W: f32 = VIEW_HALF_W * BOX_HALF_W;
const PANEL_HALF_H: f32 = VIEW_HALF_H * BOX_HALF_H;
const PANEL_CENTER_Y: f32 = -VIEW_HALF_H * BOX_BOTTOM;

/// The name-plate's own half-height, a fraction of the view half-height —
/// same convention and same number `shader.wgsl`'s `PLATE_HALF_H` uses, so
/// the text grid below starts clear of the plate instead of under it.
const PLATE_HALF_H: f32 = 0.052;
const PLATE_GAP: f32 = 0.018;

/// Text area inset from the panel's own edges, in world units. The top inset
/// also clears the name-plate, which sits centred on the panel's top edge.
const MARGIN_X: f32 = 0.08;
const MARGIN_BOTTOM: f32 = 0.04;
const TEXT_HALF_W: f32 = PANEL_HALF_W - MARGIN_X;
const TEXT_LEFT: f32 = -TEXT_HALF_W;
const TEXT_TOP: f32 = PANEL_CENTER_Y + PANEL_HALF_H - VIEW_HALF_H * PLATE_HALF_H - PLATE_GAP;
const TEXT_BOTTOM: f32 = PANEL_CENTER_Y - PANEL_HALF_H + MARGIN_BOTTOM;

/// 43 columns by 3 rows — `reader::MAX_GLYPHS` (129) is exactly this grid.
const COLS: u32 = 43;
const ROWS: u32 = 3;
const CELL_W: f32 = (TEXT_HALF_W * 2.0) / COLS as f32;
const CELL_H: f32 = (TEXT_TOP - TEXT_BOTTOM) / ROWS as f32;

/// Writes the box row at `start`, then one glyph row per revealed character
/// of `text` (clamped to the 43x3 grid), starting at `start + 1`. Returns
/// the pool length these rows need: `start + 1 + glyphs_written`.
pub unsafe fn write(start: u32, text: &str, revealed: u32, fade: f32) -> u32 {
    let cs = se_col(arena::COL_SPRITE);

    let b = &mut *se_row::<Sprite>(&cs, start);
    b.kind = 1;
    b.pos = [0.0, PANEL_CENTER_Y];
    b.size = [PANEL_HALF_W * 2.0, PANEL_HALF_H * 2.0];
    b.uv = [0.0, 0.0, 0.0, 0.0];
    b.tint = [1.0, 1.0, 1.0, fade];

    let bytes = text.as_bytes();
    let n = (revealed as usize).min(bytes.len()).min((COLS * ROWS) as usize) as u32;
    for i in 0..n {
        let col = i % COLS;
        let row = i / COLS;
        let g = &mut *se_row::<Sprite>(&cs, start + 1 + i);
        g.kind = 2;
        g.pos = [
            TEXT_LEFT + CELL_W * (col as f32 + 0.5),
            TEXT_TOP - CELL_H * (row as f32 + 0.5),
        ];
        g.size = [CELL_W, CELL_H];
        g.uv = [bytes[i as usize] as f32, 0.0, 0.0, 0.0];
        g.tint = [1.0, 1.0, 1.0, fade];
    }
    start + 1 + n
}
