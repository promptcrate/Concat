// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// B&W VHS: Black-and-white tape: grey through a green-red filter, scan lines, dark corners.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = mono(c.rgb, vec3<f32>(0.3, 0.59, 0.11));
    let row = fract(uv.y * frame.size.y / 2.0);
    g = g * (1.0 - 0.25 * step(0.5, row));
    g = vignette(g, uv, 0.35 * a);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
