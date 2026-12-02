// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Dark Cinema: Dark cinematic grade and a slow push in: cold, drained, contrast lifted.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let zoom = 1.0 + 0.08 * a * clamp(frame.clip_time, 0.0, 1.0);
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0) / zoom;
    var g = sample(vec2<f32>(0.5) + p / vec2<f32>(aspect, 1.0)).rgb;
    g = white_balance(g, 7800.0);
    g = saturation(g, 0.8);
    g = contrast(g, 1.15);
    g = film_curve(g, 0.35, 0.2);
    g = fade(g, 0.03);
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
