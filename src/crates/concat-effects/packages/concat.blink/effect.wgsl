// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Blink: the picture blinks out to black and back, the next shot
// there when the eye opens again. The swap happens in the dark middle
// of the blink.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let dip = smoothstep(0.05, 0.4, p) * (1.0 - smoothstep(0.6, 0.95, p));
    let c = mix(from_at(uv), to_at(uv), smoothstep(0.4, 0.6, p));
    return vec4<f32>(c.rgb * (1.0 - 0.96 * dip), c.a);
}
