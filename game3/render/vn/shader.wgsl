// game3's flat look. `SpriteInstance` and `View` come from contract.wgsl,
// which the host prepends: the instance input *is* the component record, at
// the record's own std430 offsets. `font.wgsl`'s bit-table functions are
// concatenated after this file at link time (see `render/vn.rs`), so the
// glyph branch below can call them directly.
//
// No atlas yet. `uv` rides in the record and reaches here untouched, so the
// day an asset module publishes a sheet the sampling is the only line that
// changes.

@group(0) @binding(0) var<uniform> view: View;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) tint: vec4<f32>,
    @location(1) quad: vec2<f32>,
    @location(2) slot: f32,
    @location(3) @interpolate(flat) kind: u32,
};

const INK: vec3<f32> = vec3<f32>(0.03, 0.04, 0.07);
const DUSK: vec3<f32> = vec3<f32>(0.11, 0.14, 0.28);
const HAZE: vec3<f32> = vec3<f32>(0.45, 0.31, 0.48);
const EMBER: vec3<f32> = vec3<f32>(0.98, 0.72, 0.46);
const EDGE: vec3<f32> = vec3<f32>(0.55, 0.78, 1.00);

// Panel geometry, fractions of the view half-extent `box.fs.wgsl` used to
// lay the furniture out against. The box row's own `pos`/`size` (written by
// `game/game3/glyph.rs`) already cover exactly the panel's view-relative
// bounds, so `quad` below spans the whole panel at -1..1 and no separate
// `View` read is needed here — the same simplification
// `game7/render/mirror/shader.wgsl` makes for its own fixed bounds.
const BOX_HALF_W: f32 = 0.90;
const BOX_HALF_H: f32 = 0.26;
const PLATE_HALF_W: f32 = 0.21;
const PLATE_HALF_H: f32 = 0.052;
const PLATE_MARGIN: f32 = 0.03;
const BOX_R: f32 = 0.22;
const BOX_FEATHER: f32 = 0.025;
const PLATE_HALF: vec2<f32> = vec2<f32>(PLATE_HALF_W / BOX_HALF_W, PLATE_HALF_H / BOX_HALF_H);
const PLATE_CENTER: vec2<f32> = vec2<f32>(
    -1.0 + PLATE_HALF_W / BOX_HALF_W + PLATE_MARGIN / BOX_HALF_W,
    1.0,
);
const PLATE: vec3<f32> = vec3<f32>(0.10, 0.09, 0.17);

// Glyph ink, ported from the deleted `text.fs.wgsl`/`text.vs.wgsl` pair.
const TEXT_INK: vec3<f32> = vec3<f32>(0.94, 0.95, 0.99);
const TEXT_SHADE: vec3<f32> = vec3<f32>(0.02, 0.02, 0.05);
const SHARP_AT: f32 = 1.20;
const SMUDGE_AT: f32 = 0.45;

// Signed distance to a rounded box centred on the origin. `hs` includes the
// corner radius.
fn sd_round_box(p: vec2<f32>, hs: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - hs + vec2<f32>(r, r);
    return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// Coverage of a distance field, feathered over `w` either side of the edge.
fn band(d: f32, w: f32) -> f32 {
    return 1.0 - smoothstep(-w, w, d);
}

// Straight-alpha compositing: `src` painted over `dst`, both already
// premultiplied by their own coverage. Ported from the deleted
// `box.fs.wgsl`, which layered body, border, plate and plate-border this way.
fn over(dst: vec4<f32>, src: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(src.rgb * src.a + dst.rgb * (1.0 - src.a), src.a + dst.a * (1.0 - src.a));
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, inst: SpriteInstance) -> VsOut {
    // Two triangles, as a quad around the sprite's centre.
    var corner = array<vec2<f32>, 6>(
        vec2<f32>(-0.5, -0.5), vec2<f32>( 0.5, -0.5), vec2<f32>( 0.5,  0.5),
        vec2<f32>(-0.5, -0.5), vec2<f32>( 0.5,  0.5), vec2<f32>(-0.5,  0.5),
    );
    let c = corner[vi];
    let world = inst.pos + c * inst.size;

    // Orthographic: the visible box is half-extents around a centre, so the
    // projection is two divides and nothing else.
    let ndc = vec2<f32>(
        (world.x - view.cx) / max(view.half_w, 0.0001),
        (world.y - view.cy) / max(view.half_h, 0.0001),
    );

    var o: VsOut;
    o.clip = vec4<f32>(ndc, 0.0, 1.0);
    o.tint = inst.tint;
    o.quad = c * 2.0;
    o.slot = inst.uv.x;
    o.kind = inst.kind;
    return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let p = i.quad;
    // Derivatives must be taken in uniform control flow, so before any branch.
    // A browser's WGSL compiler refuses them inside one.
    let quad_width = fwidth(i.quad);

    if (i.kind == 0u) {
        // A head over a body, unioned.
        let body = sd_round_box(p - vec2<f32>(0.0, -0.35), vec2<f32>(0.70, 0.64), 0.42);
        let head = sd_round_box(p - vec2<f32>(0.0, 0.62), vec2<f32>(0.34, 0.34), 0.32);
        let d = min(body, head);

        // No blending in the pipeline: outside the shape there is nothing to draw.
        let coverage = band(d, 0.02);
        if (coverage < 0.5) {
            discard;
        }

        // Hue by slot, so the cast is distinguishable without being told a name.
        let hue = fract(i.slot * 0.37 + 0.11);
        var col = mix(HAZE, EMBER, hue) * 0.75 + DUSK * 0.5;
        col *= 0.62 + 0.38 * clamp(0.55 - p.x * 0.45 - p.y * 0.18, 0.0, 1.0);

        // A rim just inside the silhouette keeps a dimmed actor readable.
        col += EDGE * band(abs(d + 0.05), 0.045) * 0.55;

        // The stage's tint carries who is lit and the fade; the shader never reads `line`.
        return vec4<f32>(col * i.tint.rgb, 1.0);
    }

    if (i.kind == 1u) {
        // The dialogue box: furniture, one instanced row sized by
        // `game/game3/glyph.rs` to exactly the panel's view-relative bounds,
        // so `p` already spans the panel at -1..1 — the same local frame
        // `box.fs.wgsl` built out of `View` by hand before this was a row.
        let d = sd_round_box(p, vec2<f32>(1.0, 1.0), BOX_R);
        let pr = min(PLATE_HALF.x, PLATE_HALF.y) * 0.35;
        let pd = sd_round_box(p - PLATE_CENTER, PLATE_HALF, pr);

        // A vertical wash, so the panel is not a flat rectangle at a glance.
        let g = clamp((1.0 - p.y) * 0.5, 0.0, 1.0);

        // Body, then its border, then the plate, then the plate's border —
        // each sits on top of the last; `over` composites them into the one
        // straight-alpha colour the target blends.
        var col = vec4<f32>(0.0, 0.0, 0.0, 0.0);
        col = over(col, vec4<f32>(mix(PLATE * 1.9, PLATE * 0.6, g), band(d, BOX_FEATHER) * 0.88));
        col = over(col, vec4<f32>(EDGE, band(abs(d + BOX_R * 0.10), BOX_FEATHER * 1.5) * 0.80));
        col = over(col, vec4<f32>(PLATE * 2.6, band(pd, BOX_FEATHER) * 0.95));
        col = over(col, vec4<f32>(EMBER, band(abs(pd + PLATE_HALF.y * 0.16), BOX_FEATHER * 1.5) * 0.85));

        // `i.tint.a` carries the stage fade (`game/game3/glyph.rs`); the box
        // dims with the rest of the scene instead of staying lit alone.
        return vec4<f32>(col.rgb * i.tint.a, col.a * i.tint.a);
    }

    if (i.kind == 2u) {
        // A glyph. `i.slot` carries the character code (`uv.x`), the same
        // convention the actor branch reads it under for its cast slot.
        let idx = font_index(u32(max(i.slot, 0.0)));
        let grid = vec2<f32>(GLYPH_COLS, GLYPH_ROWS);
        // Quad -1..1 to cell coordinates, y down, because row 0 is the top row.
        let cell = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5) * grid;

        // `fwidth` stands in for the deleted `text.vs.wgsl`'s precomputed
        // per-instance `fuzz`: both are cells-per-pixel, and the derivative
        // gets there without this module adding a varying for it.
        // `cell` is linear in the quad, so its fwidth is the quad's, scaled.
        let px = quad_width * 0.5 * grid * 0.5;
        let d = px * 0.25;
        var ink = font_ink(idx, cell + vec2<f32>(-d.x, -d.y * 0.5));
        ink += font_ink(idx, cell + vec2<f32>(d.x * 0.5, -d.y));
        ink += font_ink(idx, cell + vec2<f32>(d.x, d.y * 0.5));
        ink += font_ink(idx, cell + vec2<f32>(-d.x * 0.5, d.y));
        ink *= 0.25;

        // Too small to resolve: fade towards the glyph's average ink.
        let resolved = smoothstep(SMUDGE_AT, SHARP_AT, 1.0 / max(px.y, 1e-4));
        let cover = mix(font_density(idx), ink, resolved);
        if (cover <= 0.001) {
            discard;
        }

        let col = mix(TEXT_SHADE, TEXT_INK, cover);
        return vec4<f32>(col * i.tint.a, cover * i.tint.a);
    }

    discard;
    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
}
