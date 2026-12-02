// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// B&W Glow: Black and white with a glow: the brights gathered and screened back over the grey.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    var g = c.rgb;
    g = mono(g, vec3<f32>(0.3, 0.59, 0.11));
    g = halation(uv, g, 0.5, 8.0, vec3<f32>(1.0, 0.95, 0.85), 0.5);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
