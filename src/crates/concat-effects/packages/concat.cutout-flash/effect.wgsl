// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Cutout Flash: the old shot shrinks to a cutout and a white flash
// washes the frame, the next shot waiting underneath the flash. The
// flash peaks as the cutout is smallest.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let s = 1.0 - 0.7 * smoothstep(0.0, 0.6, p);
    let from_uv = (uv - vec2<f32>(0.5)) / s + vec2<f32>(0.5);
    let inside = all(from_uv >= vec2<f32>(0.0)) && all(from_uv <= vec2<f32>(1.0));
    var c = to_at(uv);
    if (inside) {
        c = mix(to_at(uv), from_at(from_uv), 1.0 - smoothstep(0.5, 0.9, p));
    }
    let flash = exp(-pow((p - 0.5) * 4.5, 2.0));
    return vec4<f32>(mix(c.rgb, vec3<f32>(1.0), flash * 0.65), c.a);
}
