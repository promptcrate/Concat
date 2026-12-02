// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Scent: Soft floral scent: a gentle fade, a pink-violet blush in the midtones.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 7000.0);
    g = saturation(g, 1.05);
    g = fade(g, 0.06);
    g = tint_midtones(g, vec3<f32>(0.04, 0.0, 0.03), 0.5);
    g = s_curve(g, 0.1);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
