// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Paper Ball Wipe: a crumpled ball of paper opens from the centre,
// its ragged edge spreading until it covers the frame, the next shot
// inside. The crumple is a fixed ragged edge, so the ball keeps its
// shape as it grows.

// A point in pixels about the centre of the frame.
fn centred(uv: vec2<f32>) -> vec2<f32> {
    return (uv - vec2<f32>(0.5)) * frame.size;
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let d = centred(uv);
    let r = length(d);
    let corner = 0.5 * length(frame.size);
    let half = max(0.02 * frame.size.y, 0.75);
    let sector = floor(atan2(d.y, d.x) / 0.45);
    let crumple = hash(vec2<f32>(sector, 0.0), 3.0) - 0.5;
    let radius = mix(-half, corner + half, p * p * (3.0 - 2.0 * p)) * (1.0 + 0.35 * crumple);
    let w = 1.0 - smoothstep(radius - half, radius + half, r);
    return mix(from_at(uv), to_at(uv), w);
}
