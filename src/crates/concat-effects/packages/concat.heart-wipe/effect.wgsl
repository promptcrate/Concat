// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Heart Wipe: a heart grows from the centre of the frame until it
// has swallowed the corners, the next shot inside it. The heart is a
// distance field, so its rim can be softened evenly all round.

// A heart: a square stood on its corner, with a round lobe on each
// upper side, the whole about two units high and centred.
fn heart(q0: vec2<f32>) -> f32 {
    let q = vec2<f32>(abs(q0.x), q0.y + 0.15);
    let r = vec2<f32>(q.x + q.y, q.y - q.x) * 0.70710678;
    let box = abs(r) - vec2<f32>(0.6);
    let square = length(max(box, vec2<f32>(0.0))) + min(max(box.x, box.y), 0.0);
    let lobe = length(q - vec2<f32>(0.4243, 0.4243)) - 0.6;
    return min(square, lobe);
}

// A point in pixels about the centre of the frame.
fn centred(uv: vec2<f32>) -> vec2<f32> {
    return (uv - vec2<f32>(0.5)) * frame.size;
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let corner = 0.5 * length(frame.size);
    let half = max(0.02 * frame.size.y, 0.75);
    // Grows slowly, then fast: the heart is seen whole before it fills.
    let size = max((corner * 1.6 + 2.0 * half) * p * p * (2.0 - p), 1e-3);
    let d = centred(uv) * vec2<f32>(1.0, -1.0);
    let dist = heart(d / size) * size;
    let w = 1.0 - smoothstep(-half, half, dist);
    return mix(from_at(uv), to_at(uv), w);
}
