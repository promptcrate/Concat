// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Blue-toned Peel: A blue peel-framed print: a blue lean in the midtones, dark edges.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = white_balance(g, 8800.0);
    g = saturation(g, 0.95);
    g = tint_midtones(g, vec3<f32>(-0.02, 0.0, 0.05), 0.6);
    g = vignette(g, uv, 0.3);
    g = s_curve(g, 0.1);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
