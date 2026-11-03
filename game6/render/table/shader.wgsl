// game6's look. `SpriteInstance` and `View` come from contract.wgsl, which
// the host prepends: the instance input *is* the component record.
//
// Every card is a quad around its centre. `inst.uv.x` is suit, `inst.uv.y`
// is rank (1..3), `inst.uv.z` is zone (0 stock, 1 waste, 2 foundation) — see
// render/table.rs for why zone rides along in the sprite's own uv instead of
// coming from the `card` component. A stock card (zone 0) draws as a plain
// dark/neutral tile with no suit or rank visible, face-down. A waste or
// foundation card (zone 1/2) is face-up: the suit tint already carried in
// `inst.tint`, plus a die-style pip count (1..3) punched out in a dark
// colour, reusing game5's pip layout for values 1..3.

@group(0) @binding(0) var<uniform> view: View;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) tint: vec4<f32>,
    @location(1) p: vec2<f32>,
    @location(2) @interpolate(flat) rank: f32,
    @location(3) @interpolate(flat) zone: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, inst: SpriteInstance) -> VsOut {
    var corner = array<vec2<f32>, 6>(
        vec2<f32>(-0.5, -0.5), vec2<f32>( 0.5, -0.5), vec2<f32>( 0.5,  0.5),
        vec2<f32>(-0.5, -0.5), vec2<f32>( 0.5,  0.5), vec2<f32>(-0.5,  0.5),
    );
    let c = corner[vi];
    let world = inst.pos + c * inst.size;

    // Orthographic: the visible box is half-extents around a centre.
    let ndc = vec2<f32>(
        (world.x - view.cx) / max(view.half_w, 0.0001),
        (world.y - view.cy) / max(view.half_h, 0.0001),
    );

    var o: VsOut;
    o.clip = vec4<f32>(ndc, 0.0, 1.0);
    o.tint = inst.tint;
    o.p = c;
    o.rank = inst.uv.y;
    o.zone = inst.uv.z;
    return o;
}

// Bit `i` of the mask lights pip slot `i` (row = i/3, col = i%3, row-major
// top-to-bottom) — same 3x3 layout as game5's `tiles.rs`, used here only for
// values 1..3.
fn pip_mask(v: f32) -> u32 {
    if v < 1.5 {
        return 16u;
    } else if v < 2.5 {
        return 257u;
    } else {
        return 273u;
    }
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let p = i.p;

    // Rounded-square SDF (inset from the full quad) so neighbouring cards
    // read as separate rounded cards rather than one solid sheet.
    let radius = 0.08;
    let q = abs(p) - (0.47 - radius);
    let rounded = length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - radius;
    if rounded > 0.0 {
        discard;
    }

    let face_down = i.zone < 0.5;
    if face_down {
        // Stock: a plain neutral card back, no suit or rank visible.
        return vec4<f32>(0.18, 0.19, 0.24, 1.0);
    }

    let mask = pip_mask(i.rank);
    var dot = 0.0;
    for (var idx = 0u; idx < 9u; idx = idx + 1u) {
        if (mask & (1u << idx)) != 0u {
            let row = idx / 3u;
            let col = idx % 3u;
            let center = vec2<f32>((f32(col) - 1.0) * 0.28, (1.0 - f32(row)) * 0.28);
            dot = max(dot, 1.0 - smoothstep(0.08, 0.12, length(p - center)));
        }
    }

    let pip_color = vec3<f32>(0.08, 0.08, 0.10);
    let c = mix(i.tint.rgb, pip_color, dot);
    return vec4<f32>(c, i.tint.a);
}
