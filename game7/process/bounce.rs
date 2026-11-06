//! Advances the one body's x position every tick: a hard, piecewise-linear
//! bounce between `-bound` and `bound` at constant speed (story-277's
//! "sawtooth" motion), pure function of `motion` and `clock.dt` — no input,
//! no randomness.
//!
//! `motion` is a singleton control var (`interface control` in contract.wit),
//! not a pool component, so it has no column and cannot be a `#[se::stage]`
//! parameter — `se-macro/src/stage.rs`'s `classify`/`col_ident` only resolve
//! component types that own a `COL_*` column. It is read and written the same
//! way `orbit.rs`'s `clock()` reads `Clock`: a plain pointer into the fixed
//! arena address. The stage's one queryable parameter is the pool's single
//! `Transform` row, which is where the computed `pos_x` ends up.

use crate::*;

fn clock() -> Clock {
    unsafe { *(arena::CLOCK as *const Clock) }
}

#[se::stage]
fn bounce(t: &mut Transform) {
    let dt = clock().dt;
    unsafe {
        let motion = &mut *(arena::MOTION as *mut Motion);

        motion.pos_x += motion.speed * dt;
        if motion.pos_x > motion.bound {
            motion.pos_x = motion.bound;
            motion.speed = -motion.speed;
        } else if motion.pos_x < -motion.bound {
            motion.pos_x = -motion.bound;
            motion.speed = -motion.speed;
        }

        t.pos[0] = motion.pos_x;
    }
}
