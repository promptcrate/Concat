// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Monochrome Move: Black and white with a slow push in, the picture moving as it greys.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let zoom = 1.0 + 0.1 * a * clamp(frame.clip_time, 0.0, 1.0);
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0) / zoom;
    var g = sample(vec2<f32>(0.5) + p / vec2<f32>(aspect, 1.0)).rgb;
    g = mono(g, vec3<f32>(0.3, 0.59, 0.11));
    return vec4<f32>(mix(c.rgb, g, a), c.a);
}
