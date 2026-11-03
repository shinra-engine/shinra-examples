//! The table's look: one instanced draw over the nine-card pool, following
//! game4's `swarm.rs`/game5's `tiles.rs` shape exactly — begin pass, one
//! `DRAW_INSTANCED`, end pass. A card's suit and rank ride in `uv.x`/`uv.y`;
//! its zone rides in `uv.z` (written alongside `pos` in `game/game6.rs`)
//! since `DRAW_INSTANCED` binds a single column (`COL_SPRITE`) and `zone`
//! otherwise lives only in the `card` component, which this draw never
//! touches. A face-down stock card (zone 0) draws as a plain dark tile with
//! no suit/rank visible; a face-up card (waste or foundation) shows its
//! suit as a tint and its rank as a die-style pip count, reusing game5's
//! pip-drawing approach. The clear colour carries `run.solved` — dark while
//! playing, green once solved — the same pattern `swarm.rs`/`tiles.rs` use.

use crate::render::*;
use crate::*;

#[used]
#[link_section = "se.wgsl"]
static WGSL: [u8; include_bytes!("table/shader.wgsl").len()] =
    *include_bytes!("table/shader.wgsl");

#[no_mangle]
pub extern "C" fn record() -> u32 {
    unsafe {
        let n = se_pool(arena::POOL_CARDS).len;
        let run = &*(arena::RUN as *const Run);
        let cmds = arena::COMMANDS as *mut Command;

        let (r, g, b) = if run.solved == 1 { (0.03, 0.14, 0.05) } else { (0.05, 0.06, 0.09) };
        *cmds.add(0) = Command { kind: BEGIN_PASS, clear_r: r, clear_g: g, clear_b: b, ..BLANK };
        *cmds.add(1) = Command {
            kind: DRAW_INSTANCED,
            vertices: 6,
            column: arena::COL_SPRITE,
            count: n,
            uniform_off: arena::VIEW,
            uniform_len: View::SIZE,
            ..BLANK
        };
        *cmds.add(2) = Command { kind: END_PASS, ..BLANK };

        let f = &mut *(arena::FRAME as *mut Frame);
        f.commands = arena::COMMANDS;
        f.count = 3;
        f.present = 0;
        f.epoch = f.epoch.wrapping_add(1);
        3
    }
}
