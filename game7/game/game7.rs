//! The control layer: one body bouncing left-right, mirrored below itself in
//! the previous frame (story-277's candidate B).
//!
//! Unlike every other game here, this module reads no input at all — there
//! is nothing for a player to drive. Its whole job is a one-shot seed on
//! frame 0: a starting pose for the body, fixed bounce parameters, and a
//! fixed view. Advancing `motion.pos-x` frame to frame is `process/`'s
//! business (a later task of this story), never control's.

use crate::*;

/// The one row never changes count, so it is set directly rather than
/// reconciled against a roster control var — the same fixed-count pattern
/// game5's `tiles` pool uses.
const BODIES: u32 = 1;

#[no_mangle]
pub extern "C" fn tick(frame: u32) -> u32 {
    unsafe {
        let clock = &*(arena::CLOCK as *const Clock);

        (*se_pool_mut(arena::POOL_BODIES)).len = BODIES;

        // Idempotent seed only: identical state no matter how many times
        // frame 0 runs (a reload re-enters `tick` at frame 0 too, since
        // there is no separate `start` entry point).
        if clock.frame != 0 {
            return 0;
        }

        let ct = se_col(arena::COL_TRANSFORM);
        *se_row::<Transform>(&ct, 0) = Transform {
            pos: [0.0, 0.0, 0.0],
            rot: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0, 1.0, 1.0],
            kind: 0,
            ..Transform::ZERO
        };

        let motion = &mut *(arena::MOTION as *mut Motion);
        *motion = Motion { pos_x: 0.0, speed: 1.2, bound: 2.0 };

        let view = &mut *(arena::VIEW as *mut View);
        *view = View { half_w: 3.0, half_h: 3.0, cx: 0.0, cy: 0.0 };

        0
    }
}
