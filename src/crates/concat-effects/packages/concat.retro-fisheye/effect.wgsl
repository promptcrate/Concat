// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Retro Fisheye: a fisheye bulge as a filter look, the picture
// pushed forward in the middle and darkened at the corners.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r = length(p);
    let bulge = 1.0 - 0.35 * a * (1.0 - r);
    var g = sample(vec2<f32>(0.5) + p * bulge / vec2<f32>(aspect, 1.0)).rgb;
    g = vignette(g, uv, 0.35 * a);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
