// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Helix Turn: the frame twists like a screw thread, the twist
// strongest at the rim, and the next shot unwinds out of the same
// twist. The twist peaks mid-cut and is gone at both ends.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let tw = sin(3.14159265 * p) * 2.2;
    let d = uv - vec2<f32>(0.5);
    let r = length(d);
    let rot = tw * (1.0 - r * 0.9);
    let c = cos(rot);
    let s = sin(rot);
    let spun = clamp(vec2<f32>(d.x * c - d.y * s, d.x * s + d.y * c) + vec2<f32>(0.5), vec2<f32>(0.0), vec2<f32>(1.0));
    let back = clamp(vec2<f32>(d.x * c + d.y * s, -d.x * s + d.y * c) + vec2<f32>(0.5), vec2<f32>(0.0), vec2<f32>(1.0));
    return mix(from_at(spun), to_at(back), smoothstep(0.3, 0.7, p));
}
