// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Woosh: a fast slide in from the right, a bright streak riding
// the leading edge, the outgoing shot gone in a blink.

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let e = ease(p);
    let edge = 1.0 - e;
    let half = 1.5 / frame.size.x;
    let w = smoothstep(edge - half, edge + half, uv.x);
    let streak = exp(-pow((uv.x - edge) * 30.0, 2.0)) * 0.5;
    let c = mix(from_at(uv), to_at(uv), w);
    return vec4<f32>(c.rgb + vec3<f32>(1.0, 0.95, 0.85) * streak, c.a);
}
