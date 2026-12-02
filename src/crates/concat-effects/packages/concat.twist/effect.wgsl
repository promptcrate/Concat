// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Twist: A twist: the frame wound round its middle, the centre held and the edges turned.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r = length(p);
    let ang = atan2(p.y, p.x) + 1.2 * a * (1.0 - r);
    let q = vec2<f32>(cos(ang), sin(ang)) * r;
    return sample(vec2<f32>(0.5) + q / vec2<f32>(aspect, 1.0));
}
