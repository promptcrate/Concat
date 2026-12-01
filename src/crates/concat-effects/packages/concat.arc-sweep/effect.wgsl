// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

// Arc Sweep: a sweeping arm turns round the centre while its reach
// grows, the next shot filling the swept arc as it opens. The arm
// starts at twelve and turns clockwise once round.

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = clamp(progress, 0.0, 1.0);
    let d = (uv - vec2<f32>(0.5)) * vec2<f32>(frame.size.x / frame.size.y, 1.0);
    let r = length(d);
    let reach = 0.5 * length(vec2<f32>(frame.size.x / frame.size.y, 1.0));
    let a = fract(atan2(d.x, -d.y) / 6.28318531 + 1.0);
    let wa = 1.0 - smoothstep(p - 0.02, p + 0.02, a);
    let wr = 1.0 - smoothstep(p * reach - 0.02, p * reach + 0.02, r);
    let w = wa * wr * smoothstep(0.0, 0.02, p);
    return mix(from_at(uv), to_at(uv), w);
}
