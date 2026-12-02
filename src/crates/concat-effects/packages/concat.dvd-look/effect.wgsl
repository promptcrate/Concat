// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// DVD Look: A DVD-era look: soft, a matte print, colour held back a touch.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = soften(uv, 4.0);
    g = matte(g, 0.02, 0.98);
    g = saturation(g, 0.95);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
