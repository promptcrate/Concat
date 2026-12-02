// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Convex Glitch: A convex bulge with a glitch: the frame pushed out in the middle, blocks jumping sideways.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let r = length(p);
    let bulge = 1.0 - 0.3 * a * (1.0 - r);
    let uv2 = vec2<f32>(0.5) + p * bulge / vec2<f32>(aspect, 1.0);
    let block = floor(uv2 * vec2<f32>(24.0, 14.0));
    let j = hash(block, floor(frame.time * 8.0));
    let uv3 = uv2 + vec2<f32>((j - 0.5) * 0.05 * a, 0.0);
    return sample(uv3);
}
