// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Heat Rush: a warm flash sweeps left to right with the cut, heat
// glowing along the leading edge and gone once the cut has passed.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let line = mix(-0.02, 1.02, p);
    let half = 1.5 / frame.size.x;
    let w = 1.0 - smoothstep(line - half, line + half, uv.x);
    let glow = exp(-pow((uv.x - line) * 40.0, 2.0)) * 0.8;
    let c = mix(from_at(uv), to_at(uv), w);
    return vec4<f32>(c.rgb + vec3<f32>(1.0, 0.45, 0.1) * glow, c.a);
}
