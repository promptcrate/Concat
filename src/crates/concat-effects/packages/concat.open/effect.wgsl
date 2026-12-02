// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Open: the frame parts top and bottom, the two halves sliding
// apart, the next shot in the gap between them.

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let e = ease(p);
    let gap = e * 0.5;
    let d = abs(uv.y - 0.5);
    let half = 0.02;
    let w = 1.0 - smoothstep(gap - half, gap + half, d);
    let dir = select(-1.0, 1.0, uv.y > 0.5);
    let from_uv = vec2<f32>(uv.x, clamp(uv.y + dir * e * 0.3, 0.0, 1.0));
    return mix(from_at(from_uv), to_at(uv), w);
}
