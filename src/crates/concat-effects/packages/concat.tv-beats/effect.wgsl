// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// TV Beats: A TV look on the beat: scan lines and the brightness pulsing twice a second.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let beat = 1.0 + 0.25 * a * (0.5 + 0.5 * sin(frame.time * 12.566));
    let row = fract(uv.y * frame.size.y / 2.0);
    let scan = 1.0 - 0.125 * step(0.5, row);
    let out = c.rgb * beat * scan;
    return vec4<f32>(mix(c.rgb, out, a), c.a);
}
