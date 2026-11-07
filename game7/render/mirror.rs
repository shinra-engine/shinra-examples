//! The mirror look: the one body drawn flat, with a one-frame-old reflection
//! of itself below a floor line (story-277's candidate B, story-48's
//! `FLAG_PREV` mechanism).
//!
//! Every draw here is `DRAW_FULLSCREEN`, not `DRAW_INSTANCED`, even for the
//! body itself. `se-gpu`'s pipeline builder asks the shader module for
//! literally `"vs_main"`/`"fs_main"` for every pipeline variant a module
//! needs (`crates/se-gpu/src/pipeline.rs:83,89`) — there is no per-`Command`
//! shader selection yet (`Command.shader` exists in the contract but nothing
//! in `pipeline.rs`/`replay.rs` reads it). A `DRAW_INSTANCED` pipeline
//! variant requires `vs_main` to take a `TransformInstance` parameter bound
//! at locations 0..3; a `DRAW_FULLSCREEN` pipeline variant (`column ==
//! NONE`) binds no vertex buffers at all, so the same `vs_main` cannot
//! require those locations without failing pipeline validation on the
//! fullscreen variant. And `FLAG_PREV` — the only way to read a target's
//! previous-frame history — is honoured only for `DRAW_FULLSCREEN`
//! (`replay.rs`'s `bind_for` gates the whole branch on `d.kind ==
//! DRAW_FULLSCREEN`), so the reflection composite has to be
//! `DRAW_FULLSCREEN` regardless. With exactly one body row, drawing it as a
//! procedural `DRAW_FULLSCREEN` box — built from a uniform carrying
//! `motion.pos_x`, discarding every pixel outside the box — reaches the same
//! pixels a `DRAW_INSTANCED` quad would, with one shader entry point for
//! every draw this module records.
//!
//! The uniform is this module's own 8-byte `MirrorUniform` (`mode`,
//! `pos_x`), not the contract's generated `Motion`/`View`: `view` never
//! changes after frame 0 (see `game/game7.rs`), so its `half-w`/`half-h` are
//! folded into the shader as constants, the same way game1's shader folds in
//! a fixed aspect ratio. The two scratch instances below are plain module
//! statics — written fresh every `record()` call and read back the same
//! frame, never relied on to survive a reload, which is the only kind of
//! static state this codebase's modules must avoid.

use crate::render::*;
use crate::*;

#[used]
#[link_section = "se.wgsl"]
static WGSL: [u8; include_bytes!("mirror/shader.wgsl").len()] =
    *include_bytes!("mirror/shader.wgsl");

/// `FLAG_PREV` (engine.wit: "render.command.render-flags" bit 1 — "bind
/// `sample`'s PREV history texture"). Not exported to generated game code
/// (`se-contract::emit_rust`'s `render` module only emits the four command
/// kinds, `NONE` and `BLANK`), so the bit value is named here against its
/// source instead of inlined unexplained.
const FLAG_PREV: u32 = 2;

/// Offscreen target id the history write lands in; 0 is reserved for the
/// present target and keeps no history (engine.wit, `se-gpu/src/lib.rs`).
const TARGET_HISTORY: u32 = 1;

/// What each `DRAW_FULLSCREEN` in this module reads as its uniform.
/// `mode < 0.5` draws the body procedurally at `pos_x`; otherwise the draw
/// composites the floor reflection and ignores `pos_x`.
#[repr(C)]
#[derive(Clone, Copy)]
struct MirrorUniform {
    mode: f32,
    pos_x: f32,
}

static mut BODY_UNIFORM: MirrorUniform = MirrorUniform { mode: 0.0, pos_x: 0.0 };
static mut REFLECT_UNIFORM: MirrorUniform = MirrorUniform { mode: 1.0, pos_x: 0.0 };

#[no_mangle]
pub extern "C" fn record() -> u32 {
    unsafe {
        let pos_x = (*(arena::MOTION as *const Motion)).pos_x;
        BODY_UNIFORM.pos_x = pos_x;
        let uniform_len = core::mem::size_of::<MirrorUniform>() as u32;
        let body_uniform_off = &raw const BODY_UNIFORM as u32;
        let reflect_uniform_off = &raw const REFLECT_UNIFORM as u32;

        let cmds = arena::COMMANDS as *mut Command;

        // Pass 1 — history write: paint the body, flat, into the offscreen
        // target whose PREV this frame's reflection (next frame's, really —
        // the copy to PREV happens at end of frame) will read.
        *cmds.add(0) = Command {
            kind: BEGIN_PASS,
            target: TARGET_HISTORY,
            clear_r: 0.03,
            clear_g: 0.04,
            clear_b: 0.07,
            ..BLANK
        };
        *cmds.add(1) = Command {
            kind: DRAW_FULLSCREEN,
            // `..BLANK` leaves `sample` at 0 (not `NONE`), which
            // `bind_for`'s DRAW_FULLSCREEN branch reads as "sample the
            // present target" rather than "sample nothing" — override it
            // explicitly for a draw that paints procedurally instead.
            sample: NONE,
            uniform_off: body_uniform_off,
            uniform_len,
            ..BLANK
        };
        *cmds.add(2) = Command { kind: END_PASS, ..BLANK };

        // Pass 2 — present: the real body again, then the one-frame-old
        // reflection composited below the floor line.
        *cmds.add(3) = Command {
            kind: BEGIN_PASS,
            clear_r: 0.03,
            clear_g: 0.04,
            clear_b: 0.07,
            ..BLANK
        };
        *cmds.add(4) = Command {
            kind: DRAW_FULLSCREEN,
            sample: NONE,
            uniform_off: body_uniform_off,
            uniform_len,
            ..BLANK
        };
        *cmds.add(5) = Command {
            kind: DRAW_FULLSCREEN,
            sample: TARGET_HISTORY,
            render_flags: FLAG_PREV,
            uniform_off: reflect_uniform_off,
            uniform_len,
            ..BLANK
        };
        *cmds.add(6) = Command { kind: END_PASS, ..BLANK };

        let f = &mut *(arena::FRAME as *mut Frame);
        f.commands = arena::COMMANDS;
        f.count = 7;
        f.present = 0;
        f.epoch = f.epoch.wrapping_add(1);
        7
    }
}
