// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Pixel Outline: A pixelated outline: the picture in square pixels, its edges drawn dark over it.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let q = (floor(uv * 48.0) + 0.5) / 48.0;
    let px = sample(q);
    let e = edge_at(uv);
    var out = mix(px.rgb, vec3<f32>(0.0), clamp(e * 2.0, 0.0, 1.0) * a);
    return vec4<f32>(mix(c.rgb, out, a), c.a);
}
