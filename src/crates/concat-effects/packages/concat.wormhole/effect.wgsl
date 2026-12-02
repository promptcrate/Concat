// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Wormhole: A wormhole: the frame pulled into a tunnel at its middle, turning as it falls in.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r = length(p);
    let ang = atan2(p.y, p.x) + 0.6 * a * (1.0 - r);
    let rr = r * (1.0 - 0.25 * a);
    let q = vec2<f32>(cos(ang), sin(ang)) * rr;
    return sample(vec2<f32>(0.5) + q / vec2<f32>(aspect, 1.0));
}
