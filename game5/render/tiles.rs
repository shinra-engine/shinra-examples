//! The puzzle's look: one instanced draw over the eight-tile pool, following
//! game4's `swarm.rs` shape exactly — begin pass, one `DRAW_INSTANCED`, end
//! pass. A tile's face is drawn procedurally from `uv.x` (its value, 1..8) as
//! a die-style pip pattern, so each tile is distinguishable without a text
//! pipeline (epic-39 tracks that separately). The clear colour carries
//! `run.solved` — dark while playing, green once solved — the same
//! "win state visible from the clear colour alone" pattern `swarm.rs` uses.

use crate::render::*;
use crate::*;

#[used]
#[link_section = "se.wgsl"]
static WGSL: [u8; include_bytes!("tiles/shader.wgsl").len()] =
    *include_bytes!("tiles/shader.wgsl");

#[no_mangle]
pub extern "C" fn record() -> u32 {
    unsafe {
        let n = se_pool(arena::POOL_TILES).len;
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
