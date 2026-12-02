// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Trippy Ripples: Ripples with psychedelic colour: rings bending the picture, saturation pushed high.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r = length(p);
    let wave = sin(r * 28.0 - frame.time * 3.0);
    let shift = wave * 0.012 * a * exp(-r * 1.5);
    let dir = select(vec2<f32>(0.0), p / max(r, 1e-4), r > 1e-4);
    var g = sample(uv + dir * shift / vec2<f32>(aspect, 1.0)).rgb;
    g = saturation(g, 1.3);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
