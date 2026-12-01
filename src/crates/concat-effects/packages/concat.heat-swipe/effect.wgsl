// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Heat Swipe: the next shot slides in from the left with a hot
// orange glow burning along its leading edge, cooling as it settles.
// It arrives fast and slows to a stop.

fn arrive(p: f32) -> f32 {
    let q = 1.0 - clamp(p, 0.0, 1.0);
    return 1.0 - q * q * q;
}

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let t = arrive(progress);
    let card = vec2<f32>(uv.x + (1.0 - t), uv.y);
    let inside = card.x >= 0.0 && card.x <= 1.0;
    if (inside) {
        return to_at(card);
    }
    let gap = max(card.x - 1.0, 0.0) * frame.size.x;
    let glow = exp(-gap / (0.05 * frame.size.y)) * min(t * 4.0, 1.0);
    let under = from_at(uv);
    return vec4<f32>(under.rgb * (1.0 + 0.25 * glow) + vec3<f32>(1.0, 0.45, 0.12) * glow * 0.55, under.a);
}
