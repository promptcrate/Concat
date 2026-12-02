// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Kiosk Swap: the outgoing shot slides out to the left while the
// next slides in from the right, the two swapping places.

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let e = ease(p);
    let to_uv = vec2<f32>(uv.x - (1.0 - e), uv.y);
    if (to_uv.x >= 0.0 && to_uv.x <= 1.0) {
        return to_at(to_uv);
    }
    let from_uv = vec2<f32>(clamp(uv.x + e, 0.0, 1.0), uv.y);
    return from_at(from_uv);
}
