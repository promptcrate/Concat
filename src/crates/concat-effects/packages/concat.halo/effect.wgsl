// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Halo: A blurred halo: the picture's own light gathered soft and screened back over it.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let soft = soften(uv, 10.0);
    let glow = soft * 0.6 * a;
    let out = screen(c.rgb, glow);
    return vec4<f32>(mix(c.rgb, out, a), c.a);
}
