// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Blink Open: A blink open: the picture appearing through a growing circle, like an eye opening.

struct Params { progress: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let aspect = frame.size.x / frame.size.y;
    let d = length((uv - vec2<f32>(0.5)) * vec2<f32>(aspect, 1.0));
    let r = clamp(params.progress, 0.0, 1.0) * 1.2;
    let w = 1.0 - smoothstep(r - 0.03, r + 0.03, d);
    return vec4<f32>(mix(vec3<f32>(0.0), c.rgb, w), c.a);
}
