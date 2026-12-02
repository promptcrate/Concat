// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Box-in Swipe: A box-in swipe: the picture arriving in a box that grows across the frame.

struct Params { progress: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let edge = clamp(params.progress, 0.0, 1.0);
    let w = 1.0 - smoothstep(edge - 0.02, edge + 0.02, uv.x);
    return vec4<f32>(mix(vec3<f32>(0.0), c.rgb, w), c.a);
}
