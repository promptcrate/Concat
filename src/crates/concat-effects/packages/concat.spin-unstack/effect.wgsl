// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Spin Unstack: A spinning unstack: the frame turning and settling, larger as it lands.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let aspect = frame.size.x / frame.size.y;
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0);
    let t = clamp(frame.clip_time, 0.0, 1.0);
    let ang = (1.0 - t) * 1.5 * a;
    let sc = 1.0 + 0.15 * (1.0 - t) * a;
    let cs = cos(ang);
    let sn = sin(ang);
    let m = mat2x2<f32>(cs, -sn, sn, cs);
    let q = m * p * sc;
    return sample(vec2<f32>(0.5) + q / vec2<f32>(aspect, 1.0));
}
