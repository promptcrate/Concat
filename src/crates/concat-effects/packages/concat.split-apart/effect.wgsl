// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Split Apart: the frame tears in two down the middle and each half
// slides away, the next shot waiting underneath, a soft shadow on it
// along the parting edges.

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * q * (q * (q * 6.0 - 15.0) + 10.0);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let open = ease(p);
    let side = select(1.0, -1.0, uv.x < 0.5);
    let shift = -side * 0.5 * open;
    let from_x = uv.x + shift;
    let on_half = select(from_x > 0.5, from_x < 0.5, side < 0.0);
    let behind_uv = (uv - vec2<f32>(0.5)) * 0.96 + vec2<f32>(0.5);
    let gap = abs(uv.x - 0.5) - 0.5 * open;
    let shade = 1.0 - 0.4 * (1.0 - smoothstep(0.0, 0.05, gap)) * smoothstep(0.0, 0.05, open);
    if (on_half) {
        return from_at(vec2<f32>(from_x, uv.y));
    }
    let behind = to_at(behind_uv);
    return vec4<f32>(behind.rgb * shade, behind.a);
}
