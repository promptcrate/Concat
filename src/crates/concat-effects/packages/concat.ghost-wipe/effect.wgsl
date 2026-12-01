// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Ghost Wipe: the old shot turns into a pale ghost that drifts and
// fades, the next shot already showing through it. The ghost swells
// a little and pales as it leaves.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let ghost = 1.0 - smoothstep(0.0, 0.85, p);
    let scale = 1.0 + 0.12 * p;
    let from_uv = (uv - vec2<f32>(0.5)) / scale + vec2<f32>(0.5, 0.5 - 0.04 * p);
    let f = from_at(from_uv);
    let t = to_at(uv);
    var c = t.rgb * (1.0 - ghost) + f.rgb * ghost;
    let pale = ghost * 0.15 * sin(3.14159265 * p);
    c = mix(c, vec3<f32>(1.0), pale);
    return vec4<f32>(c, mix(t.a, f.a, ghost));
}
