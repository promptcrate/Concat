// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Arc Stripe Wipe: the frame is cut into concentric arc stripes
// that turn to the next shot one after another, round and round,
// outwards. Each stripe sweeps a full turn before the next begins.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let d = (uv - vec2<f32>(0.5)) * vec2<f32>(frame.size.x / frame.size.y, 1.0);
    let r = length(d);
    let reach = 0.5 * length(vec2<f32>(frame.size.x / frame.size.y, 1.0));
    let stripes = 6.0;
    let a = fract(atan2(d.x, -d.y) / 6.28318531 + 1.0);
    let stripe = floor(r / reach * stripes);
    let thr = (stripe + a) / (stripes + 1.0);
    let w = smoothstep(thr - 0.03, thr + 0.03, p) * smoothstep(0.0, 0.02, p);
    return mix(from_at(uv), to_at(uv), w);
}
