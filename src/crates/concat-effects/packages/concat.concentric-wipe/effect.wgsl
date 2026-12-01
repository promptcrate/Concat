// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Concentric Wipe: rings spread out from the centre one after
// another, each ring bringing the next shot with it until the frame
// is covered. Each ring turns at its own moment, so the change moves
// outward in steps instead of one smooth wash.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let d = (uv - vec2<f32>(0.5)) * vec2<f32>(frame.size.x / frame.size.y, 1.0);
    let r = length(d);
    let reach = 0.5 * length(vec2<f32>(frame.size.x / frame.size.y, 1.0));
    let bands = 5.0;
    let idx = floor(r / reach * bands);
    let stagger = (idx + 0.5 * (1.0 + sin(idx * 2.7))) / bands;
    let w = smoothstep(stagger - 0.04, stagger + 0.04, p);
    return mix(from_at(uv), to_at(uv), w);
}
