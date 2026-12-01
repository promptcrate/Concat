// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Shutter Slam: horizontal slats slam shut over the old shot, then
// open again on the next shot. The first half of the cut closes the
// shutter, the second half opens it.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let closing = p < 0.5;
    let ph = select((p - 0.5) * 2.0, p * 2.0, closing);
    let half_h = select(0.5 * (1.0 - ph), 0.5 * ph, closing);
    let v = fract(uv.y * 8.0);
    let on_bar = v < half_h || v > 1.0 - half_h;
    if (on_bar) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    return select(to_at(uv), from_at(uv), closing);
}
