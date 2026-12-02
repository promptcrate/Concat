// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Dispersion: Pixels dispersing: the colour channels pulled apart along the radius, like light through a prism edge.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r = length(p);
    let dir = select(vec2<f32>(0.0), p / max(r, 1e-4), r > 1e-4);
    let o = dir * 0.012 * a / vec2<f32>(aspect, 1.0);
    let col = vec3<f32>(sample(uv + o).r, sample(uv).g, sample(uv - o).b);
    return vec4<f32>(mix(c.rgb, col, a), c.a);
}
