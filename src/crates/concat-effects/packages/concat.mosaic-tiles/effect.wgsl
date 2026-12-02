// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Mosaic Tiles: The picture recomposed as mosaic tiles, each tile drawn from another tile of the frame.

struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let a = clamp(params.amount, 0.0, 100.0) / 100.0;
    let tile = floor(uv * 8.0);
    let hx = hash(tile, 1.0);
    let hy = hash(tile, 2.0);
    let nt = vec2<f32>(floor(hx * 8.0), floor(hy * 8.0));
    let inner = fract(uv * 8.0);
    let warped = sample((nt + inner) / 8.0);
    return vec4<f32>(mix(c.rgb, warped.rgb, a), c.a);
}
