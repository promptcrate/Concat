// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Superimpose: the two shots lie on top of each other in the
// middle of the cut, a double exposure that resolves into the next
// shot. The middle of the cut runs a little brighter, as two
// exposures on one frame would.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let w = smoothstep(0.15, 0.85, p);
    let a = from_at(uv);
    let b = to_at(uv);
    let both = a.rgb * (1.0 - w) + b.rgb * w;
    let double = a.rgb * b.rgb * 0.9 * sin(3.14159265 * p);
    return vec4<f32>(both + double, mix(a.a, b.a, w));
}
