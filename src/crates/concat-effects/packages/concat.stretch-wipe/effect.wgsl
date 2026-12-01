// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Stretch Wipe: the outgoing shot stretches sideways as it leaves,
// the next shot sliding in over it from the left, settling unstretched.

fn ease(p: f32) -> f32 {
    let q = clamp(p, 0.0, 1.0);
    return q * q * (3.0 - 2.0 * q);
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let e = ease(p);
    // The outgoing shot stretches: a narrowing slice of it is pulled
    // across the whole frame as it leaves.
    let stretch = 1.0 + 3.0 * e;
    let from_uv = vec2<f32>(clamp(uv.x / stretch + 0.5 * e, 0.0, 1.0), uv.y);
    // The incoming shot slides in from the left, full size at rest.
    let to_uv = vec2<f32>(uv.x + (1.0 - e), uv.y);
    if (to_uv.x >= 0.0 && to_uv.x <= 1.0) {
        return to_at(to_uv);
    }
    return from_at(from_uv);
}
