// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Glare Sweep: a band of bright glare sweeps diagonally across the
// cut while one shot melts into the next behind it. The glare peaks
// mid-cut and is gone at both ends.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let d = (uv.x + uv.y) * 0.5;
    let band = exp(-pow((d - p) * 5.0, 2.0));
    let glare = band * sin(3.14159265 * p);
    let c = mix(from_at(uv), to_at(uv), smoothstep(0.2, 0.8, p));
    return vec4<f32>(c.rgb + vec3<f32>(1.0, 0.93, 0.75) * glare * 0.85, c.a);
}
