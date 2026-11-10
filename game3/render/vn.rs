//! The visual-novel look: one instanced draw over every sprite in the pool,
//! kind-branched for actor (0), box (1) and glyph (2) rows alike — one
//! `vs_main`/`fs_main` pair, since `se-gpu`'s pipeline builder always asks a
//! shader module for literally those two entry points (see
//! `game7/render/mirror.rs`'s header comment for why a `DRAW_FULLSCREEN`
//! command cannot share this module's instanced pipeline).

use crate::render::*;
use crate::*;

/// `vn/shader.wgsl` followed by `vn/font.wgsl`, concatenated here rather
/// than linked as two `se.wgsl` statics (section-concatenation order across
/// statics isn't a guarantee this crate wants to lean on). `font.wgsl`
/// itself is unchanged — only `fn`/`const` declarations, so appending its
/// text after the entry points above is a plain textual include.
const WGSL_SRC: &str = concat!(include_str!("vn/shader.wgsl"), include_str!("vn/font.wgsl"));

#[used]
#[link_section = "se.wgsl"]
static WGSL: [u8; WGSL_SRC.len()] = {
    let src = WGSL_SRC.as_bytes();
    let mut out = [0u8; WGSL_SRC.len()];
    let mut i = 0;
    while i < src.len() {
        out[i] = src[i];
        i += 1;
    }
    out
};


#[no_mangle]
pub extern "C" fn record() -> u32 {
    unsafe {
        let n = se_pool(arena::POOL_SPRITES).len;
        let cmds = arena::COMMANDS as *mut Command;

        *cmds.add(0) = Command {
            kind: BEGIN_PASS,
            clear_r: 0.03,
            clear_g: 0.04,
            clear_b: 0.07,
            ..BLANK
        };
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
