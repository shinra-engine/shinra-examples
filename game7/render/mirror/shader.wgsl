// game7's mirror look. One `vs_main`/`fs_main` pair serves every draw this
// module records (see render/mirror.rs for why every draw here is
// `DRAW_FULLSCREEN`, including the body itself): a fullscreen triangle built
// from `vertex_index` alone, identical to `se-gpu`'s own
// `history.rs`/`offscreen.rs` test shaders, with `MirrorUniform.mode`
// picking which of the two things a given draw paints.
//
// `view` never changes after `game/game7.rs`'s frame-0 seed, so its bounds
// are folded in here as constants rather than read from a uniform — the same
// choice game1's shader makes for its fixed aspect ratio.

struct MirrorUniform { mode: f32, pos_x: f32 };
@group(0) @binding(0) var<uniform> u: MirrorUniform;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VsOut {
    let p = vec2<f32>(f32((vi << 1u) & 2u), f32(vi & 2u));
    var o: VsOut;
    o.clip = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    o.ndc = p * 2.0 - 1.0;
    o.uv = vec2<f32>(p.x, 1.0 - p.y);
    return o;
}

const HALF_W: f32 = 3.0;
const HALF_H: f32 = 3.0;
const BODY_HALF: f32 = 0.35;
const BODY_Y: f32 = 0.9;
const FLOOR_Y: f32 = 0.0;
const BODY_COLOR: vec3<f32> = vec3<f32>(0.55, 0.75, 0.95);

fn world_of(ndc: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(ndc.x * HALF_W, ndc.y * HALF_H);
}

/// Inverse of `vs_main`'s `uv.y` construction, for turning a mirrored
/// world-space y back into the texture-space v to sample target 1's history
/// at.
fn uv_y_of(world_y: f32) -> f32 {
    return (1.0 - world_y / HALF_H) * 0.5;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let w = world_of(i.ndc);

    if (u.mode < 0.5) {
        // The body: a solid box at (pos_x, BODY_Y). Everywhere else is
        // discarded so the pass's own clear colour shows through.
        if (abs(w.x - u.pos_x) > BODY_HALF || abs(w.y - BODY_Y) > BODY_HALF) {
            discard;
        }
        return vec4<f32>(BODY_COLOR, 1.0);
    }

    // The reflection: below the floor line only (above it, the real body
    // drawn earlier in this same pass already shows through untouched).
    // Sample target 1's PREV — last frame's finished history write — at the
    // position mirrored across the floor, so the image is exactly one frame
    // old, flipped vertically.
    if (w.y > FLOOR_Y) {
        discard;
    }
    let mirrored_y = 2.0 * FLOOR_Y - w.y;
    return textureSample(se_tex, se_samp, vec2<f32>(i.uv.x, uv_y_of(mirrored_y)));
}
