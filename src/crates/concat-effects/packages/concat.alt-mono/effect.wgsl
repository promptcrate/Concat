// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Alt. B&W: Alternating colour and black-and-white across a split screen: one half grey, one half colour.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let m = mono(c.rgb, vec3<f32>(0.3, 0.59, 0.11));
    let half = select(m, c.rgb, uv.x > 0.5);
    return vec4<f32>(mix(c.rgb, half, a), c.a);
}
