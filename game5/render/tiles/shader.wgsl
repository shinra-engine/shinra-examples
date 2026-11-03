// game5's look. `SpriteInstance` and `View` come from contract.wgsl, which the
// host prepends: the instance input *is* the component record.
//
// Every tile is a quad around its centre, filled with its tint, with a
// die-style pip pattern punched out in a dark colour so the value (1..8,
// carried in `uv.x`) reads without a text pipeline. The nine pip slots are a
// 3x3 grid inside the tile; which slots are lit is a fixed bitmask per value:
//   1 center   2 diagonal   3 diagonal+center   4 corners   5 corners+center
//   6 two columns of three   7 six+center   8 all but center

@group(0) @binding(0) var<uniform> view: View;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) tint: vec4<f32>,
    @location(1) p: vec2<f32>,
    @location(2) @interpolate(flat) value: f32,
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
    o.value = inst.uv.x;
    return o;
}

// Bit `i` of the mask lights pip slot `i` (row = i/3, col = i%3, row-major
// top-to-bottom). Fixed per value 1..8 — see the layout note above.
fn pip_mask(v: f32) -> u32 {
    if v < 1.5 {
        return 16u;
    } else if v < 2.5 {
        return 257u;
    } else if v < 3.5 {
        return 273u;
    } else if v < 4.5 {
        return 325u;
    } else if v < 5.5 {
        return 341u;
    } else if v < 6.5 {
        return 365u;
    } else if v < 7.5 {
        return 381u;
    } else {
        return 495u;
    }
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let p = i.p;
    let mask = pip_mask(i.value);

    var dot = 0.0;
    for (var idx = 0u; idx < 9u; idx = idx + 1u) {
        if (mask & (1u << idx)) != 0u {
            let row = idx / 3u;
            let col = idx % 3u;
            let center = vec2<f32>((f32(col) - 1.0) * 0.28, (1.0 - f32(row)) * 0.28);
            dot = max(dot, 1.0 - smoothstep(0.08, 0.12, length(p - center)));
        }
    }

    // Rounded-square SDF (inset from the full quad) so neighbouring tiles
    // read as separate rounded tiles rather than one solid sheet.
    let radius = 0.08;
    let q = abs(p) - (0.47 - radius);
    let rounded = length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - radius;
    if rounded > 0.0 {
        discard;
    }

    let pip_color = vec3<f32>(0.08, 0.08, 0.10);
    let c = mix(i.tint.rgb, pip_color, dot);
    return vec4<f32>(c, i.tint.a);
}
