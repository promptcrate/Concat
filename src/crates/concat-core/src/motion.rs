// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! A clip's moves: how it comes on, how it goes off, and what it does in
//! between.
//!
//! A move is applied where the clip is placed, after its keys: it moves,
//! turns, scales and fades the whole picture in the frame, so a small
//! picture slides as a card and a title pops as a title - never the pixels
//! inside a fixed box. Every move is a pure function of the clip's own time
//! and length, so a frame drawn cold is the frame played into.
//!
//! An entrance and an exit are the two halves of one motion through rest:
//! [`Move::pose`] at `s` from -1 (arriving) through 0 (at rest) to 1
//! (gone). "Slide Left" comes on moving left and goes off moving left;
//! "Zoom In" grows into place and grows on out of it. A loop runs the
//! whole clip, under both.

/// How a clip comes on or goes off. Named for the way it moves.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Move {
    /// Fades through.
    Fade,
    /// Travels left a whole frame.
    SlideLeft,
    /// Travels right a whole frame.
    SlideRight,
    /// Travels up a whole frame.
    SlideUp,
    /// Travels down a whole frame.
    SlideDown,
    /// Grows: from small into place, and on past it.
    ZoomIn,
    /// Shrinks: from large into place, and on to small.
    ZoomOut,
    /// Springs up from nothing past its size and settles; goes with a
    /// little wind-up.
    Pop,
    /// Falls: in from above with a bounce, out below under gravity.
    Drop,
    /// Floats up a little as it fades.
    Rise,
    /// Turns a whole turn clockwise as it grows or shrinks.
    Spin,
    /// Turns over like a card about its upright.
    Flip,
    /// Turns over like a card about its flat: the height squashes
    /// where Flip squashes the width.
    FlipVertical,
    /// Swings in like a sign on a hook; drops off its hinge on the way out.
    Swing,
    /// Squashed flat and wide, springing back to shape.
    Squash,
    /// Grows with a bounce, landing on its size after a few hops.
    Bounce,
    /// Springs up ringing, overshooting and settling in waves.
    Elastic,
    /// Falls from above and lands with a squash, like a stamp.
    Stomp,
    /// Leans in, tipped to one side, and settles upright.
    Tilt,
    /// Spirals in, turning a turn and a half as it grows and drifts.
    Whirl,
    /// Jump-cuts in: stepped sideways jumps with a flicker.
    Glitch,
    /// Sweeps across while fading through.
    Sweep,
    /// Arrives shaking, a small rapid tremble that settles.
    Tremble,
    /// Turns end over end, pinching at each quarter turn.
    Tumble,
    /// Sways in sideways, swinging wider then settling.
    SwayIn,
    /// Lunges forward, half a frame, growing as it comes.
    Lunge,
    /// Turns half a turn: upside down at either end, upright at rest.
    HalfTurn,
    /// Fades through in steps, like film grain clearing.
    Dissolve,
    /// Rolls in from the side, turning as it travels.
    Roll,
    /// Sinks half a frame while fading.
    Sink,
    /// Grows from half its size, staying fully visible.
    Expand,
    /// Shrinks from half again its size into place.
    Contract,
    /// Turns a whole turn in the air, hopping as it goes.
    Cartwheel,
    /// Unfolds sideways from a sliver.
    Unfold,
    /// Unrolls downward from a flat strip.
    Unroll,
}

impl Move {
    /// Every move, in the order the picker lists them.
    pub const ALL: [Move; 35] = [
        Move::Fade,
        Move::SlideLeft,
        Move::SlideRight,
        Move::SlideUp,
        Move::SlideDown,
        Move::ZoomIn,
        Move::ZoomOut,
        Move::Pop,
        Move::Drop,
        Move::Rise,
        Move::Spin,
        Move::Flip,
        Move::FlipVertical,
        Move::Swing,
        Move::Squash,
        Move::Bounce,
        Move::Elastic,
        Move::Stomp,
        Move::Tilt,
        Move::Whirl,
        Move::Glitch,
        Move::Sweep,
        Move::Tremble,
        Move::Tumble,
        Move::SwayIn,
        Move::Lunge,
        Move::HalfTurn,
        Move::Dissolve,
        Move::Roll,
        Move::Sink,
        Move::Expand,
        Move::Contract,
        Move::Cartwheel,
        Move::Unfold,
        Move::Unroll,
    ];

    /// The move's name in documents and the API.
    pub fn name(self) -> &'static str {
        match self {
            Move::Fade => "fade",
            Move::SlideLeft => "slide-left",
            Move::SlideRight => "slide-right",
            Move::SlideUp => "slide-up",
            Move::SlideDown => "slide-down",
            Move::ZoomIn => "zoom-in",
            Move::ZoomOut => "zoom-out",
            Move::Pop => "pop",
            Move::Drop => "drop",
            Move::Rise => "rise",
            Move::Spin => "spin",
            Move::Flip => "flip",
            Move::FlipVertical => "flip-vertical",
            Move::Swing => "swing",
            Move::Squash => "squash",
            Move::Bounce => "bounce",
            Move::Elastic => "elastic",
            Move::Stomp => "stomp",
            Move::Tilt => "tilt",
            Move::Whirl => "whirl",
            Move::Glitch => "glitch",
            Move::Sweep => "sweep",
            Move::Tremble => "tremble",
            Move::Tumble => "tumble",
            Move::SwayIn => "sway-in",
            Move::Lunge => "lunge",
            Move::HalfTurn => "half-turn",
            Move::Dissolve => "dissolve",
            Move::Roll => "roll",
            Move::Sink => "sink",
            Move::Expand => "expand",
            Move::Contract => "contract",
            Move::Cartwheel => "cartwheel",
            Move::Unfold => "unfold",
            Move::Unroll => "unroll",
        }
    }

    /// The move a name spells, ignoring case; None for any other.
    pub fn parse(name: &str) -> Option<Move> {
        Move::ALL
            .into_iter()
            .find(|candidate| candidate.name().eq_ignore_ascii_case(name.trim()))
    }

    /// The pose at `s`: -1 arriving, 0 at rest, 1 gone; eased already.
    pub fn pose(self, s: f64) -> Pose {
        let s = s.clamp(-1.0, 1.0);
        let gone = s.abs();
        // Coming on decelerates into place; going off accelerates away.
        let travel = if s < 0.0 {
            -(1.0 - ease_out(1.0 - gone))
        } else {
            ease_in(gone)
        };
        let mut pose = Pose::REST;
        match self {
            Move::Fade => pose.opacity = 1.0 - gone,
            Move::SlideLeft => pose.dx = -travel,
            Move::SlideRight => pose.dx = travel,
            Move::SlideUp => pose.dy = -travel,
            Move::SlideDown => pose.dy = travel,
            Move::ZoomIn => {
                pose.scale = (travel * 1.2).exp2();
                pose.opacity = 1.0 - travel.abs().powf(1.5);
            }
            Move::ZoomOut => {
                pose.scale = (-travel * 1.2).exp2();
                pose.opacity = 1.0 - travel.abs().powf(1.5);
            }
            Move::Pop => {
                if s < 0.0 {
                    let p = 1.0 - gone;
                    pose.scale = back_out(p).max(0.0);
                    pose.opacity = (p * 5.0).min(1.0);
                } else {
                    pose.scale = 1.0 - back_in(gone);
                    pose.opacity = ((1.0 - gone) * 5.0).min(1.0);
                }
            }
            Move::Drop => {
                if s < 0.0 {
                    pose.dy = -(1.0 - bounce_out(1.0 - gone)) * 1.1;
                } else {
                    pose.dy = gone * gone * 1.2;
                }
            }
            Move::Rise => {
                pose.dy = -travel * 0.12;
                pose.opacity = 1.0 - travel.abs();
            }
            Move::Spin => {
                pose.rotation = travel * 360.0;
                pose.scale = (1.0 - travel.abs()).max(0.0);
                pose.opacity = 1.0 - travel.abs().powi(3);
            }
            Move::Flip => pose.stretch_x = (travel * std::f64::consts::FRAC_PI_2).cos(),
            Move::FlipVertical => pose.stretch_y = (travel * std::f64::consts::FRAC_PI_2).cos(),
            Move::Swing => {
                if s < 0.0 {
                    let p = 1.0 - gone;
                    pose.rotation = -40.0 * (1.0 - p).powi(2) * (p * 11.0).cos();
                    pose.opacity = (p * 4.0).min(1.0);
                } else {
                    pose.rotation = -35.0 * gone * gone;
                    pose.dy = gone.powi(3) * 1.3;
                }
            }
            Move::Squash => {
                if s < 0.0 {
                    let p = elastic_out(1.0 - gone);
                    pose.stretch_x = 1.0 + (1.0 - p) * 1.4;
                    pose.stretch_y = p.max(0.0);
                    pose.opacity = ((1.0 - gone) * 6.0).min(1.0);
                } else {
                    pose.stretch_x = 1.0 + gone * 0.8;
                    pose.stretch_y = 1.0 - gone;
                }
            }
            Move::Bounce => {
                if s < 0.0 {
                    let p = 1.0 - gone;
                    pose.scale = bounce_out(p).max(0.0);
                    pose.opacity = (p * 5.0).min(1.0);
                } else {
                    pose.scale = (1.0 - bounce_out(gone)).max(0.0);
                    pose.opacity = ((1.0 - gone) * 5.0).min(1.0);
                }
            }
            Move::Elastic => {
                if s < 0.0 {
                    let p = 1.0 - gone;
                    pose.scale = elastic_out(p).max(0.0);
                    pose.opacity = (p * 5.0).min(1.0);
                } else {
                    pose.scale = (1.0 - elastic_out(gone)).max(0.0);
                    pose.opacity = ((1.0 - gone) * 5.0).min(1.0);
                }
            }
            Move::Stomp => {
                if s < 0.0 {
                    let p = bounce_out(1.0 - gone);
                    pose.dy = -(1.0 - p) * 0.9;
                    pose.stretch_y = 0.55 + 0.45 * p;
                    pose.stretch_x = 1.15 - 0.15 * p;
                    pose.opacity = ((1.0 - gone) * 4.0).min(1.0);
                } else {
                    pose.dy = gone * gone * 1.2;
                    pose.stretch_y = 1.0 - gone * 0.4;
                    pose.opacity = 1.0 - gone;
                }
            }
            Move::Tilt => {
                pose.rotation = travel * 24.0;
            }
            Move::Whirl => {
                pose.rotation = travel * 540.0;
                pose.scale = 1.0 - gone * 0.7;
                pose.dy = travel * 0.15;
            }
            Move::Glitch => {
                // Stepped jumps: the same step all the way through one
                // slice of the move, then a cut to the next.
                let step = (gone * 8.0).floor();
                pose.dx = travel * 0.5 + 0.06 * gone * (unit(step, 1) * 2.0 - 1.0);
                pose.dy = 0.05 * gone * (unit(step, 2) * 2.0 - 1.0);
                if unit(step, 3) > 0.7 {
                    pose.opacity = 1.0 - 0.35 * gone;
                }
            }
            Move::Sweep => {
                pose.dx = travel;
                pose.opacity = 1.0 - gone;
            }
            Move::Tremble => {
                pose.dx = 0.02 * gone * (gone * 20.0).sin();
                pose.scale = 1.0 + 0.05 * gone * (gone * 20.0 + 1.0).sin();
            }
            Move::Tumble => {
                pose.rotation = travel * 360.0;
                let pinch = (travel * std::f64::consts::TAU).sin().powi(2);
                pose.stretch_x = 1.0 - 0.3 * pinch;
                pose.stretch_y = 1.0 - 0.15 * pinch;
            }
            Move::SwayIn => {
                let w = gone * (gone * 2.5 * std::f64::consts::PI).sin();
                pose.dx = 0.3 * w;
                pose.rotation = 4.0 * w;
            }
            Move::Lunge => {
                pose.dx = travel * 0.6;
                pose.scale = 1.0 + 0.15 * gone;
            }
            Move::HalfTurn => {
                pose.rotation = travel * 180.0;
            }
            Move::Dissolve => {
                // Stepped opacity: the same step all the way through
                // one eighth of the move, then a cut to the next.
                let step = (gone * 8.0).floor() / 8.0;
                pose.opacity = 1.0 - step;
            }
            Move::Roll => {
                pose.dx = travel;
                pose.rotation = travel * 360.0;
            }
            Move::Sink => {
                pose.dy = travel * 0.5;
                pose.opacity = 1.0 - gone;
            }
            Move::Expand => {
                pose.scale = 1.0 - 0.5 * gone;
            }
            Move::Contract => {
                pose.scale = 1.0 + 0.5 * gone;
            }
            Move::Cartwheel => {
                pose.rotation = travel * 360.0;
                // The hop: up mid-move, home at either end - a
                // parabola, so both ends are exactly at rest.
                pose.dy = -0.6 * gone * (1.0 - gone);
            }
            Move::Unfold => {
                pose.stretch_x = 1.0 - gone;
                pose.opacity = 1.0 - gone;
            }
            Move::Unroll => {
                pose.stretch_y = 1.0 - gone;
                pose.opacity = 1.0 - gone;
            }
        }
        pose
    }
}

/// What a clip does over its whole length, again and again.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Cycle {
    /// Swells a little and settles.
    Pulse,
    /// Two quick beats, then rest.
    Heartbeat,
    /// Bobs up and down with a slight tilt.
    Float,
    /// Rocks back and forth quickly.
    Wiggle,
    /// Leans side to side, slowly.
    Sway,
    /// Twitches in place.
    Jitter,
    /// Turns round and round.
    Spin,
    /// Dims and returns now and then, like a failing bulb.
    Flicker,
    /// Fades a little and back, slowly.
    Breathe,
    /// Drifts side to side, level, without turning.
    Drift,
    /// Shimmers: quick, shallow brightness ripples.
    Shimmer,
    /// Hops up and down, squashing a little at each landing.
    Bounce,
    /// Jump-cuts in place: stepped sideways jumps with a flicker.
    Glitch,
    /// Shakes fast and smooth, side to side.
    Shake,
    /// Breathes wide, then tall, and back.
    Stretch,
    /// Turns over like a card and back, twice a lap.
    Flip,
    /// Flaps over like a page and back, twice a lap.
    Flap,
    /// Drifts up steadily, starting over each lap.
    Scroll,
    /// Falls a little and starts over, every lap.
    Drop,
    /// Goes dim for a blink, once a lap.
    Flash,
    /// Ripples: quick, shallow scale waves.
    Ripple,
    /// Circles slowly, round and round.
    Orbit,
    /// Undulates up and down in a travelling wave.
    Wave,
    /// Wobbles like jelly: tilts while its width and height trade.
    Wobble,
    /// Trembles fast and tiny, scale and place together.
    Tremble,
    /// Hops cleanly, up and down once a lap, no squash.
    Hop,
    /// Turns upside down and back, once a lap.
    Turn,
    /// Swells slowly to well past its size, then settles.
    Swell,
    /// Blinks off for half of every lap, like a cursor.
    Blink,
    /// Shrinks a little and returns, the mirror of a pulse.
    Shrink,
    /// Rises and fades, starting over every lap.
    Lift,
    /// Pumps wide, growing and shrinking past rest both ways.
    Pump,
    /// Dips down and back, once a lap.
    Dip,
    /// Rolls along, turning a whole turn a lap as it drifts.
    Roll,
    /// Leans to one side and back, without drifting.
    Lean,
    /// Glides diagonally, down and across and back.
    Glide,
    /// Vibrates very fast, barely moving.
    Vibrate,
    /// Hops in steps, landing hard each step.
    PixelHop,
    /// Rocks slowly side to side, a wide swing with no drift.
    Rock,
}

impl Cycle {
    /// Every loop, in the order the picker lists them.
    pub const ALL: [Cycle; 39] = [
        Cycle::Pulse,
        Cycle::Heartbeat,
        Cycle::Float,
        Cycle::Wiggle,
        Cycle::Sway,
        Cycle::Jitter,
        Cycle::Spin,
        Cycle::Flicker,
        Cycle::Breathe,
        Cycle::Drift,
        Cycle::Shimmer,
        Cycle::Bounce,
        Cycle::Glitch,
        Cycle::Shake,
        Cycle::Stretch,
        Cycle::Flip,
        Cycle::Flap,
        Cycle::Scroll,
        Cycle::Drop,
        Cycle::Flash,
        Cycle::Ripple,
        Cycle::Orbit,
        Cycle::Wave,
        Cycle::Wobble,
        Cycle::Tremble,
        Cycle::Hop,
        Cycle::Turn,
        Cycle::Swell,
        Cycle::Blink,
        Cycle::Shrink,
        Cycle::Lift,
        Cycle::Pump,
        Cycle::Dip,
        Cycle::Roll,
        Cycle::Lean,
        Cycle::Glide,
        Cycle::Vibrate,
        Cycle::PixelHop,
        Cycle::Rock,
    ];

    /// The loop's name in documents and the API.
    pub fn name(self) -> &'static str {
        match self {
            Cycle::Pulse => "pulse",
            Cycle::Heartbeat => "heartbeat",
            Cycle::Float => "float",
            Cycle::Wiggle => "wiggle",
            Cycle::Sway => "sway",
            Cycle::Jitter => "jitter",
            Cycle::Spin => "spin",
            Cycle::Flicker => "flicker",
            Cycle::Breathe => "breathe",
            Cycle::Drift => "drift",
            Cycle::Shimmer => "shimmer",
            Cycle::Bounce => "bounce",
            Cycle::Glitch => "glitch",
            Cycle::Shake => "shake",
            Cycle::Stretch => "stretch",
            Cycle::Flip => "flip",
            Cycle::Flap => "flap",
            Cycle::Scroll => "scroll",
            Cycle::Drop => "drop",
            Cycle::Flash => "flash",
            Cycle::Ripple => "ripple",
            Cycle::Orbit => "orbit",
            Cycle::Wave => "wave",
            Cycle::Wobble => "wobble",
            Cycle::Tremble => "tremble",
            Cycle::Hop => "hop",
            Cycle::Turn => "turn",
            Cycle::Swell => "swell",
            Cycle::Blink => "blink",
            Cycle::Shrink => "shrink",
            Cycle::Lift => "lift",
            Cycle::Pump => "pump",
            Cycle::Dip => "dip",
            Cycle::Roll => "roll",
            Cycle::Lean => "lean",
            Cycle::Glide => "glide",
            Cycle::Vibrate => "vibrate",
            Cycle::PixelHop => "pixel-hop",
            Cycle::Rock => "rock",
        }
    }

    /// The loop a name spells, ignoring case; None for any other.
    pub fn parse(name: &str) -> Option<Cycle> {
        Cycle::ALL
            .into_iter()
            .find(|candidate| candidate.name().eq_ignore_ascii_case(name.trim()))
    }

    /// The pose `phase` cycles in (a whole number is a lap), at `amount`
    /// (1 as designed, 0 still, 2 twice as much).
    pub fn pose(self, phase: f64, amount: f64) -> Pose {
        let a = amount.max(0.0);
        let turn = std::f64::consts::TAU * phase;
        let lap = phase - phase.floor();
        let mut pose = Pose::REST;
        match self {
            Cycle::Pulse => pose.scale = 1.0 + 0.06 * a * (0.5 - 0.5 * turn.cos()),
            Cycle::Heartbeat => {
                let beat = |at: f64| (-((lap - at) / 0.045).powi(2)).exp();
                pose.scale = 1.0 + 0.09 * a * (beat(0.1) + 0.7 * beat(0.28));
            }
            Cycle::Float => {
                pose.dy = -0.02 * a * turn.sin();
                pose.rotation = 1.5 * a * (turn + 1.0).sin();
            }
            Cycle::Wiggle => pose.rotation = 6.0 * a * (turn * 2.0).sin(),
            Cycle::Sway => {
                pose.rotation = 4.0 * a * turn.sin();
                pose.dx = 0.012 * a * turn.sin();
            }
            Cycle::Jitter => {
                let step = (phase * 12.0).floor();
                pose.dx = 0.008 * a * (unit(step, 1) * 2.0 - 1.0);
                pose.dy = 0.008 * a * (unit(step, 2) * 2.0 - 1.0);
                pose.rotation = 0.8 * a * (unit(step, 3) * 2.0 - 1.0);
            }
            Cycle::Spin => pose.rotation = if a > 0.0 { 360.0 * lap } else { 0.0 },
            Cycle::Flicker => {
                let step = (phase * 10.0).floor();
                if unit(step, 4) > 0.65 {
                    pose.opacity = (1.0 - 0.6 * a).clamp(0.0, 1.0);
                }
            }
            Cycle::Breathe => {
                pose.opacity = (1.0 - 0.35 * a * (0.5 - 0.5 * turn.cos())).clamp(0.0, 1.0);
            }
            Cycle::Drift => {
                pose.dx = 0.02 * a * turn.sin();
            }
            Cycle::Shimmer => {
                let ripple = 0.5 - 0.5 * (turn * 3.0).cos();
                pose.opacity = (1.0 - 0.12 * a * ripple).clamp(0.0, 1.0);
                pose.scale = 1.0 + 0.01 * a * ripple;
            }
            Cycle::Bounce => {
                let hop = 0.5 - 0.5 * turn.cos();
                pose.dy = -0.05 * a * hop * hop;
                let land = 0.5 + 0.5 * turn.cos();
                pose.stretch_y = 1.0 - 0.06 * a * land;
                pose.stretch_x = 1.0 + 0.03 * a * land;
            }
            Cycle::Glitch => {
                let step = (phase * 8.0).floor();
                pose.dx = 0.02 * a * (unit(step, 1) * 2.0 - 1.0);
                pose.dy = 0.015 * a * (unit(step, 2) * 2.0 - 1.0);
                pose.stretch_x = 1.0 + 0.08 * a * (unit(step, 4) * 2.0 - 1.0);
                if unit(step, 3) > 0.7 {
                    pose.opacity = (1.0 - 0.5 * a).clamp(0.0, 1.0);
                }
            }
            Cycle::Shake => {
                pose.dx = 0.012 * a * (turn * 6.0).sin();
                pose.dy = 0.006 * a * (turn * 6.0 + 1.3).sin();
            }
            Cycle::Stretch => {
                pose.stretch_x = 1.0 + 0.08 * a * turn.sin();
                pose.stretch_y = 1.0 - 0.08 * a * turn.sin();
            }
            Cycle::Flip => {
                pose.stretch_x = turn.cos().abs();
            }
            Cycle::Flap => {
                pose.stretch_y = turn.cos().abs();
            }
            Cycle::Scroll => {
                pose.dy = -0.04 * a * lap;
            }
            Cycle::Drop => {
                pose.dy = 0.05 * a * lap * lap;
                pose.stretch_y = 1.0 - 0.05 * a * lap;
            }
            Cycle::Flash => {
                let dip = (-((lap - 0.5) / 0.08).powi(2)).exp();
                pose.opacity = (1.0 - 0.5 * a * dip).clamp(0.0, 1.0);
            }
            Cycle::Ripple => {
                let ripple = 0.5 - 0.5 * (turn * 3.0).cos();
                pose.scale = 1.0 + 0.03 * a * ripple;
                pose.dy = 0.008 * a * (turn * 3.0).sin();
            }
            Cycle::Orbit => {
                pose.dx = 0.02 * a * turn.sin();
                pose.dy = 0.02 * a * turn.cos();
            }
            Cycle::Wave => {
                // A travelling wave: up and down twice a lap, drifting
                // across with it, never turning.
                pose.dy = -0.02 * a * (turn * 2.0).sin();
                pose.dx = 0.008 * a * (turn * 2.0).cos();
            }
            Cycle::Wobble => {
                // Jelly: tilts one way while its width and height trade
                // the other.
                pose.rotation = 5.0 * a * turn.sin();
                pose.stretch_x = 1.0 + 0.06 * a * turn.cos();
                pose.stretch_y = 1.0 - 0.06 * a * turn.cos();
            }
            Cycle::Tremble => {
                // Fast and tiny, smooth where Jitter steps: the scale
                // and the place tremble together.
                pose.scale = 1.0 + 0.015 * a * (turn * 8.0).sin();
                pose.dx = 0.004 * a * (turn * 8.0 + 1.0).sin();
            }
            Cycle::Hop => {
                // One clean hop a lap: up mid-lap, home at either end,
                // and - unlike Bounce - never squashed at the landing.
                let hop = 0.5 - 0.5 * turn.cos();
                pose.dy = -0.05 * a * hop;
            }
            Cycle::Turn => {
                // Upside down halfway round, upright again at the lap's
                // end, then over the other way.
                pose.rotation = 180.0 * a * turn.sin();
            }
            Cycle::Swell => {
                // A slow swell, bigger than a pulse and held longer at
                // the top.
                let swell = 0.5 - 0.5 * turn.cos();
                pose.scale = 1.0 + 0.12 * a * swell * swell;
            }
            Cycle::Blink => {
                // Off for the second half of every lap, on for the
                // first: a cursor's blink, not Flicker's random cut.
                if lap >= 0.5 {
                    pose.opacity = (1.0 - 0.6 * a).clamp(0.0, 1.0);
                }
            }
            Cycle::Shrink => {
                // The mirror of a pulse: smaller mid-lap, back to size
                // at either end.
                pose.scale = 1.0 - 0.08 * a * (0.5 - 0.5 * turn.cos());
            }
            Cycle::Lift => {
                // Rises and fades as the lap runs out, then starts over
                // - Scroll with the fade Scroll never has.
                pose.dy = -0.04 * a * lap;
                pose.opacity = (1.0 - 0.5 * a * lap).clamp(0.0, 1.0);
            }
            Cycle::Pump => {
                // Past rest both ways: bigger, then smaller, every lap.
                pose.scale = 1.0 + 0.10 * a * turn.sin();
            }
            Cycle::Dip => {
                // Down and back, once a lap: the opposite of Hop.
                let dip = 0.5 - 0.5 * turn.cos();
                pose.dy = 0.04 * a * dip;
            }
            Cycle::Roll => {
                // Turns a whole turn a lap, like Spin, but drifts
                // sideways as it rolls instead of turning in place.
                pose.rotation = if a > 0.0 { 360.0 * lap } else { 0.0 };
                pose.dx = 0.02 * a * turn.sin();
            }
            Cycle::Lean => {
                // Leans to one side and back, never drifting: Sway's
                // lean without its sideways travel.
                pose.rotation = 6.0 * a * (0.5 - 0.5 * turn.cos());
            }
            Cycle::Glide => {
                // Down and across together, and back: a diagonal drift,
                // where Drift only ever moves across.
                pose.dx = 0.02 * a * turn.sin();
                pose.dy = 0.012 * a * turn.sin();
            }
            Cycle::Vibrate => {
                // Very fast and very small, smooth where Jitter steps
                // and still where Shake swings.
                pose.dx = 0.004 * a * (turn * 12.0).sin();
            }
            Cycle::PixelHop => {
                // A hop in four hard steps: the height holds, then cuts
                // to the next, where Hop rises smoothly.
                let step = (lap * 4.0).floor() / 4.0;
                let hop = 0.5 - 0.5 * (std::f64::consts::TAU * step).cos();
                pose.dy = -0.05 * a * hop;
            }
            Cycle::Rock => {
                // A wide slow rock: further over than Sway, and with no
                // sideways travel at all.
                pose.rotation = 10.0 * a * turn.sin();
            }
        }
        pose
    }
}

/// An entrance or an exit: which move, over how many seconds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Moving {
    /// The move.
    pub kind: Move,
    /// Seconds it takes.
    pub seconds: f64,
}

/// A loop: which, how many seconds a lap, and how much.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Looping {
    /// The loop.
    pub kind: Cycle,
    /// Seconds a lap takes.
    pub seconds: f64,
    /// How much of it: 1 as designed.
    pub amount: f64,
}

/// A clip's entrance, exit and loop, any of them.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Motion {
    /// How it comes on.
    pub enter: Option<Moving>,
    /// How it goes off.
    pub exit: Option<Moving>,
    /// What it does all along.
    pub cycle: Option<Looping>,
}

impl Motion {
    /// True when it does nothing.
    pub fn is_empty(&self) -> bool {
        self.enter.is_none() && self.exit.is_none() && self.cycle.is_none()
    }

    /// The pose `local` seconds into a clip `length` seconds long. An
    /// entrance and an exit that would overlap on a short clip share it,
    /// each shortened by the same factor.
    pub fn pose_at(&self, local: f64, length: f64) -> Pose {
        let length = length.max(0.0);
        let local = local.clamp(0.0, length);
        let enter = self.enter.map_or(0.0, |m| m.seconds.max(0.0));
        let exit = self.exit.map_or(0.0, |m| m.seconds.max(0.0));
        let fit = if enter + exit > length && enter + exit > 0.0 {
            length / (enter + exit)
        } else {
            1.0
        };
        let mut pose = Pose::REST;
        if let Some(moving) = self.enter {
            let span = enter * fit;
            if span > 0.0 && local < span {
                pose = pose.then(moving.kind.pose(local / span - 1.0));
            }
        }
        if let Some(moving) = self.exit {
            let span = exit * fit;
            let left = length - local;
            if span > 0.0 && left < span {
                pose = pose.then(moving.kind.pose(1.0 - left / span));
            }
        }
        if let Some(looping) = self.cycle {
            let lap = looping.seconds.max(0.05);
            pose = pose.then(looping.kind.pose(local / lap, looping.amount));
        }
        pose
    }
}

/// Where a move has the picture: moved by `dx` frame widths and `dy` frame
/// heights, its scale and stretches multiplied, turned by `rotation`
/// degrees clockwise, its opacity multiplied.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose {
    /// Across, in frame widths.
    pub dx: f64,
    /// Down, in frame heights.
    pub dy: f64,
    /// A factor on the scale.
    pub scale: f64,
    /// Degrees clockwise.
    pub rotation: f64,
    /// A factor on the opacity.
    pub opacity: f64,
    /// A factor on the width alone.
    pub stretch_x: f64,
    /// A factor on the height alone.
    pub stretch_y: f64,
}

impl Pose {
    /// No move at all.
    pub const REST: Pose = Pose {
        dx: 0.0,
        dy: 0.0,
        scale: 1.0,
        rotation: 0.0,
        opacity: 1.0,
        stretch_x: 1.0,
        stretch_y: 1.0,
    };

    /// This pose with `other` on top of it.
    pub fn then(self, other: Pose) -> Pose {
        Pose {
            dx: self.dx + other.dx,
            dy: self.dy + other.dy,
            scale: self.scale * other.scale,
            rotation: self.rotation + other.rotation,
            opacity: self.opacity * other.opacity,
            stretch_x: self.stretch_x * other.stretch_x,
            stretch_y: self.stretch_y * other.stretch_y,
        }
    }
}

fn ease_out(p: f64) -> f64 {
    1.0 - (1.0 - p).powi(3)
}

fn ease_in(p: f64) -> f64 {
    p * p * p
}

/// Past the end and back: an overshoot of about a tenth.
fn back_out(p: f64) -> f64 {
    let c = 1.70158;
    let q = p - 1.0;
    1.0 + (c + 1.0) * q.powi(3) + c * q * q
}

/// A wind-up before the move: dips below nought first.
fn back_in(p: f64) -> f64 {
    let c = 1.70158;
    (c + 1.0) * p.powi(3) - c * p * p
}

/// A ball dropped on a floor, landing at one.
fn bounce_out(p: f64) -> f64 {
    let n = 7.5625;
    let d = 2.75;
    if p < 1.0 / d {
        n * p * p
    } else if p < 2.0 / d {
        let q = p - 1.5 / d;
        n * q * q + 0.75
    } else if p < 2.5 / d {
        let q = p - 2.25 / d;
        n * q * q + 0.9375
    } else {
        let q = p - 2.625 / d;
        n * q * q + 0.984375
    }
}

/// A spring let go at nought, ringing down onto one.
fn elastic_out(p: f64) -> f64 {
    if p <= 0.0 {
        return 0.0;
    }
    if p >= 1.0 {
        return 1.0;
    }
    1.0 - (-7.0 * p).exp() * (p * 14.0).cos()
}

/// A number in 0..1 from a step and a stream, the same on every machine.
fn unit(step: f64, stream: u32) -> f64 {
    let mut h = (step as i64 as u32) ^ stream.wrapping_mul(0x9e37_79b9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    f64::from(h) / f64::from(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn every_move_is_at_rest_at_rest() {
        for kind in Move::ALL {
            assert_eq!(kind.pose(0.0), Pose::REST, "{kind:?}");
        }
    }

    #[test]
    fn a_slide_comes_on_and_goes_off_the_way_it_is_named() {
        assert!(
            close(Move::SlideLeft.pose(-1.0).dx, 1.0),
            "arrives from the right"
        );
        assert!(
            close(Move::SlideLeft.pose(1.0).dx, -1.0),
            "leaves to the left"
        );
        assert!(
            close(Move::SlideUp.pose(-1.0).dy, 1.0),
            "arrives from below"
        );
    }

    #[test]
    fn an_entrance_and_an_exit_frame_the_clip() {
        let motion = Motion {
            enter: Some(Moving {
                kind: Move::Fade,
                seconds: 0.5,
            }),
            exit: Some(Moving {
                kind: Move::Fade,
                seconds: 0.5,
            }),
            cycle: None,
        };
        assert!(close(motion.pose_at(0.0, 4.0).opacity, 0.0));
        assert!(close(motion.pose_at(0.25, 4.0).opacity, 0.5));
        assert_eq!(motion.pose_at(2.0, 4.0), Pose::REST);
        assert!(close(motion.pose_at(3.75, 4.0).opacity, 0.5));
        assert!(close(motion.pose_at(4.0, 4.0).opacity, 0.0));
    }

    #[test]
    fn a_short_clip_shares_itself_between_entrance_and_exit() {
        let motion = Motion {
            enter: Some(Moving {
                kind: Move::Fade,
                seconds: 1.0,
            }),
            exit: Some(Moving {
                kind: Move::Fade,
                seconds: 1.0,
            }),
            cycle: None,
        };
        // One second long: each gets half, so the middle is at rest.
        assert!(close(motion.pose_at(0.5, 1.0).opacity, 1.0));
        assert!(close(motion.pose_at(0.25, 1.0).opacity, 0.5));
    }

    #[test]
    fn a_loop_comes_back_to_where_it_began() {
        // Jitter, Flicker and Glitch are random steps by design, not laps.
        for kind in Cycle::ALL
            .into_iter()
            .filter(|kind| !matches!(kind, Cycle::Jitter | Cycle::Flicker | Cycle::Glitch))
        {
            let a = kind.pose(0.0, 1.0);
            let b = kind.pose(3.0, 1.0);
            assert!(close(a.scale, b.scale) && close(a.dy, b.dy), "{kind:?}");
        }
    }

    #[test]
    fn spin_turns_all_the_way_round_every_lap() {
        // Part 6's Spin (Combo): the footage turns continuously, a whole
        // turn a lap - the man upside down halfway round - rather than
        // rocking back and forth. A lap ends where it began, so the next
        // lap starts over instead of unwinding.
        for (phase, turn) in [(0.0, 0.0), (0.25, 90.0), (0.5, 180.0), (0.75, 270.0)] {
            assert!(
                close(Cycle::Spin.pose(phase, 1.0).rotation, turn),
                "at {phase} of a lap"
            );
        }
        assert!(close(Cycle::Spin.pose(1.0, 1.0).rotation, 0.0));
        assert!(close(Cycle::Spin.pose(1.5, 1.0).rotation, 180.0));
        assert_eq!(Cycle::Spin.pose(0.5, 0.0).rotation, 0.0, "still at 0");
    }

    #[test]
    fn a_clip_slides_in_and_fades_out_where_it_is_placed() {
        use crate::time::Rational;
        use crate::timeline::{Clip, MediaRef};
        let mut clip = Clip::new(
            MediaRef::new("a.mp4"),
            Rational::from_int(2),
            Rational::from_int(4),
        );
        clip.motion = Some(Motion {
            enter: Some(Moving {
                kind: Move::SlideLeft,
                seconds: 1.0,
            }),
            exit: Some(Moving {
                kind: Move::Fade,
                seconds: 1.0,
            }),
            cycle: None,
        });
        // Its first frame is a whole frame to the right; by a second in it is home.
        assert!(close(
            clip.transform_at(Rational::from_int(2)).offset_x,
            1.0
        ));
        assert!(close(
            clip.transform_at(Rational::from_int(3)).offset_x,
            0.0
        ));
        assert!((clip.opacity_at(Rational::from_int(4)) - 1.0).abs() < 1e-6);
        assert!((clip.opacity_at(Rational::new(11, 2)) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn names_read_back() {
        for kind in Move::ALL {
            assert_eq!(Move::parse(kind.name()), Some(kind));
        }
        for kind in Cycle::ALL {
            assert_eq!(Cycle::parse(kind.name()), Some(kind));
        }
    }

    #[test]
    fn bounce_grows_by_hops_and_elastic_rings_past_rest() {
        // Bounce starts at nothing and lands on its size.
        assert!(close(Move::Bounce.pose(-1.0).scale, 0.0));
        assert!(close(Move::Bounce.pose(0.0).scale, 1.0));
        // Elastic overshoots past resting size on the way in: the ring
        // is what separates it from Pop's single overshoot.
        let mid = Move::Elastic.pose(-0.7).scale;
        assert!(mid > 1.0, "elastic rings past 1, got {mid}");
        assert!(close(Move::Elastic.pose(0.0).scale, 1.0));
    }

    #[test]
    fn stomp_lands_flat_and_drift_stays_level() {
        let landing = Move::Stomp.pose(-0.05);
        assert!(landing.dy.abs() < 0.05, "nearly home: {landing:?}");
        assert!((landing.stretch_y - 1.0).abs() < 0.1);
        // Drift moves across only: no turn, no rise, at any phase.
        for phase in [0.0, 0.25, 0.5, 0.75] {
            let pose = Cycle::Drift.pose(phase, 1.0);
            assert_eq!(pose.rotation, 0.0);
            assert_eq!(pose.dy, 0.0);
            assert_eq!(pose.scale, 1.0);
        }
        // Shimmer is shallow: never more than a ripple of opacity.
        for phase in [0.0, 0.125, 0.25, 0.5] {
            let pose = Cycle::Shimmer.pose(phase, 1.0);
            assert!(pose.opacity >= 0.85, "shimmer stays bright: {pose:?}");
        }
    }

    #[test]
    fn flip_vertical_squashes_down_where_flip_squashes_across() {
        // The mirror of Flip: the height collapses to nothing at either
        // end and the width never moves.
        for s in [-1.0, -0.5, 0.5, 1.0] {
            let pose = Move::FlipVertical.pose(s);
            assert_eq!(pose.stretch_x, 1.0, "the width never moves: {pose:?}");
            assert!(pose.stretch_y < 1.0, "the height squashes: {pose:?}");
        }
        assert!(close(Move::FlipVertical.pose(-1.0).stretch_y, 0.0));
        assert!(close(Move::FlipVertical.pose(1.0).stretch_y, 0.0));
        assert_eq!(Move::FlipVertical.pose(0.0), Pose::REST);
        // And Flip itself is unchanged: it squashes across, never down.
        assert_eq!(Move::Flip.pose(-0.5).stretch_y, 1.0);
        assert!(Move::Flip.pose(-0.5).stretch_x < 1.0);
    }

    #[test]
    fn the_new_moves_each_move_their_own_way() {
        // Whirl turns a turn and a half, smaller and drifted at the ends.
        let whirl = Move::Whirl.pose(1.0);
        assert!(close(whirl.rotation, 540.0), "{whirl:?}");
        assert!(whirl.scale < 1.0 && whirl.dy > 0.0, "{whirl:?}");
        // Glitch jumps in steps: two slices of the move disagree.
        let early = Move::Glitch.pose(-0.9);
        let late = Move::Glitch.pose(-0.2);
        assert!(
            early.dx != late.dx || early.dy != late.dy,
            "steps differ: {early:?} vs {late:?}"
        );
        // Sweep travels like a slide but fades like a fade.
        let sweep = Move::Sweep.pose(-1.0);
        assert!(
            close(sweep.dx, -1.0) && close(sweep.opacity, 0.0),
            "{sweep:?}"
        );
        // Tremble shakes without leaving: no whole-frame travel.
        let tremble = Move::Tremble.pose(-1.0);
        assert!(tremble.dx.abs() < 0.05, "{tremble:?}");
        // Tumble turns a whole turn at full size, pinching mid-turn.
        assert!(close(Move::Tumble.pose(1.0).rotation, 360.0));
        let tumble = Move::Tumble.pose(-0.75);
        assert!(
            tumble.rotation < 0.0 && tumble.rotation > -360.0,
            "{tumble:?}"
        );
        assert!(
            tumble.stretch_x < 1.0,
            "pinched at the quarter turn: {tumble:?}"
        );
        assert_eq!(Move::Tumble.pose(1.0).scale, 1.0);
        // SwayIn swings sideways and settles; Lunge stops half a frame
        // out, grown; HalfTurn is upside down at either end.
        assert!(Move::SwayIn.pose(-1.0).dx.abs() > 0.0);
        let lunge = Move::Lunge.pose(-1.0);
        assert!(close(lunge.dx, -0.6) && lunge.scale > 1.0, "{lunge:?}");
        assert!(close(Move::HalfTurn.pose(-1.0).rotation, -180.0));
        assert!(close(Move::HalfTurn.pose(1.0).rotation, 180.0));
    }

    #[test]
    fn the_new_loops_each_move_their_own_way() {
        // Bounce hops: up mid-lap, squashed at the landing.
        let bounce = Cycle::Bounce.pose(0.5, 1.0);
        assert!(bounce.dy < 0.0, "up mid-lap: {bounce:?}");
        assert!(Cycle::Bounce.pose(0.0, 1.0).stretch_y < 1.0);
        // Glitch jumps in steps, unlike Jitter's small twitch: a bigger
        // sideways jump and a stretch.
        let glitch = Cycle::Glitch.pose(0.13, 1.0);
        assert!(
            glitch.dx.abs() > 0.008 || glitch.stretch_x != 1.0,
            "a real jump: {glitch:?}"
        );
        // Shake is smooth and fast: the same phase a lap later agrees.
        let shake_a = Cycle::Shake.pose(0.0, 1.0);
        let shake_b = Cycle::Shake.pose(1.0, 1.0);
        assert!(close(shake_a.dx, shake_b.dx) && close(shake_a.dy, shake_b.dy));
        // Stretch trades width for height; Flip and Flap turn over on
        // their own axes, edge-on mid-turn.
        let stretch = Cycle::Stretch.pose(0.25, 1.0);
        assert!(
            stretch.stretch_x > 1.0 && stretch.stretch_y < 1.0,
            "{stretch:?}"
        );
        assert!(close(Cycle::Flip.pose(0.25, 1.0).stretch_x, 0.0));
        assert_eq!(Cycle::Flip.pose(0.25, 1.0).stretch_y, 1.0);
        assert!(close(Cycle::Flap.pose(0.25, 1.0).stretch_y, 0.0));
        assert_eq!(Cycle::Flap.pose(0.25, 1.0).stretch_x, 1.0);
        // Scroll climbs and Drop falls, each starting over per lap.
        assert!(Cycle::Scroll.pose(0.5, 1.0).dy < 0.0);
        assert!(Cycle::Drop.pose(0.5, 1.0).dy > 0.0);
        // Flash is bright except for one blink mid-lap.
        assert!(Cycle::Flash.pose(0.0, 1.0).opacity > 0.99);
        assert!(Cycle::Flash.pose(0.5, 1.0).opacity < 0.6);
        // Ripple ripples three times a lap; Orbit circles.
        assert!(Cycle::Ripple.pose(1.0 / 6.0, 1.0).scale > 1.0);
        let orbit = Cycle::Orbit.pose(0.25, 1.0);
        assert!(orbit.dx > 0.0 && orbit.dy.abs() < 1e-9, "{orbit:?}");
    }

    #[test]
    fn the_build_14_moves_each_move_their_own_way() {
        // Dissolve fades in steps, not smoothly: two slices of the move
        // sit on different steps.
        let early = Move::Dissolve.pose(-0.9);
        let late = Move::Dissolve.pose(-0.2);
        assert!(
            early.opacity != late.opacity,
            "steps differ: {early:?} vs {late:?}"
        );
        assert!(close(Move::Dissolve.pose(-1.0).opacity, 0.0));
        assert!(close(Move::Dissolve.pose(1.0).opacity, 0.0));
        // Roll travels a whole frame while turning a whole turn.
        let roll = Move::Roll.pose(-1.0);
        assert!(
            close(roll.dx, -1.0) && close(roll.rotation, -360.0),
            "{roll:?}"
        );
        assert!(close(Move::Roll.pose(1.0).rotation, 360.0));
        // Sink sinks half a frame and fades; no whole-frame travel.
        let sink = Move::Sink.pose(-1.0);
        assert!(close(sink.dy, -0.5) && close(sink.opacity, 0.0), "{sink:?}");
        // Expand grows from half size without fading; Contract shrinks
        // from half again its size, also without fading.
        let expand = Move::Expand.pose(-1.0);
        assert!(
            close(expand.scale, 0.5) && close(expand.opacity, 1.0),
            "{expand:?}"
        );
        let contract = Move::Contract.pose(-1.0);
        assert!(
            close(contract.scale, 1.5) && close(contract.opacity, 1.0),
            "{contract:?}"
        );
        // Cartwheel turns a whole turn with a hop mid-move, home at
        // either end.
        let cartwheel = Move::Cartwheel.pose(-0.5);
        assert!(
            cartwheel.rotation < 0.0 && cartwheel.dy < 0.0,
            "{cartwheel:?}"
        );
        assert!(close(Move::Cartwheel.pose(-1.0).rotation, -360.0));
        assert!(close(Move::Cartwheel.pose(-1.0).dy, 0.0));
        // Unfold opens sideways from nothing; Unroll opens downward.
        assert!(close(Move::Unfold.pose(-1.0).stretch_x, 0.0));
        assert_eq!(Move::Unfold.pose(-1.0).stretch_y, 1.0);
        assert!(close(Move::Unfold.pose(-0.5).stretch_x, 0.5));
        assert!(close(Move::Unroll.pose(-1.0).stretch_y, 0.0));
        assert_eq!(Move::Unroll.pose(-1.0).stretch_x, 1.0);
        assert!(close(Move::Unroll.pose(1.0).stretch_y, 0.0));
    }

    #[test]
    fn the_build_14_loops_each_move_their_own_way() {
        // Wave undulates twice a lap and never turns.
        assert!(Cycle::Wave.pose(0.125, 1.0).dy < 0.0);
        assert_eq!(Cycle::Wave.pose(0.25, 1.0).rotation, 0.0);
        // Wobble tilts while its width and height trade places.
        let wobble = Cycle::Wobble.pose(0.0, 1.0);
        assert!(
            wobble.stretch_x > 1.0 && wobble.stretch_y < 1.0,
            "{wobble:?}"
        );
        // Tremble is fast and tiny: the scale trembles past rest.
        assert!(Cycle::Tremble.pose(1.0 / 32.0, 1.0).scale > 1.0);
        // Hop hops with no squash at the landing, unlike Bounce.
        let hop = Cycle::Hop.pose(0.5, 1.0);
        assert!(hop.dy < 0.0, "{hop:?}");
        assert_eq!(Cycle::Hop.pose(0.0, 1.0).stretch_y, 1.0);
        // Turn is upside down a quarter lap in, and over the other way
        // three quarters in.
        assert!(close(Cycle::Turn.pose(0.25, 1.0).rotation, 180.0));
        assert!(close(Cycle::Turn.pose(0.75, 1.0).rotation, -180.0));
        // Swell is bigger than a pulse; Shrink is its mirror.
        assert!(close(Cycle::Swell.pose(0.5, 1.0).scale, 1.12));
        assert!(close(Cycle::Shrink.pose(0.5, 1.0).scale, 0.92));
        // Blink is on for the first half of the lap, off for the second.
        assert!(close(Cycle::Blink.pose(0.25, 1.0).opacity, 1.0));
        assert!(Cycle::Blink.pose(0.75, 1.0).opacity < 0.6);
        // Lift rises and fades as the lap runs out.
        let lift = Cycle::Lift.pose(0.5, 1.0);
        assert!(lift.dy < 0.0 && lift.opacity < 1.0, "{lift:?}");
        assert!(close(Cycle::Lift.pose(0.0, 1.0).opacity, 1.0));
        // Pump goes past rest both ways; Dip dips down and back.
        assert!(close(Cycle::Pump.pose(0.25, 1.0).scale, 1.1));
        assert!(close(Cycle::Pump.pose(0.75, 1.0).scale, 0.9));
        assert!(Cycle::Dip.pose(0.5, 1.0).dy > 0.0);
        // Roll turns a whole turn a lap while drifting sideways, and
        // stays still at amount zero like Spin.
        assert!(close(Cycle::Roll.pose(0.5, 1.0).rotation, 180.0));
        assert!(Cycle::Roll.pose(0.25, 1.0).dx > 0.0);
        assert_eq!(Cycle::Roll.pose(0.5, 0.0).rotation, 0.0);
        // Lean leans one way and back without drifting; Rock rocks wide
        // with no drift either.
        assert!(close(Cycle::Lean.pose(0.5, 1.0).rotation, 6.0));
        assert_eq!(Cycle::Lean.pose(0.25, 1.0).dx, 0.0);
        assert!(close(Cycle::Rock.pose(0.25, 1.0).rotation, 10.0));
        assert_eq!(Cycle::Rock.pose(0.25, 1.0).dx, 0.0);
        assert_eq!(Cycle::Rock.pose(0.25, 1.0).dy, 0.0);
        // Glide moves down and across together, diagonally.
        let glide = Cycle::Glide.pose(0.25, 1.0);
        assert!(glide.dx > 0.0 && glide.dy > 0.0, "{glide:?}");
        // Vibrate barely moves, and never more than its four thousandths.
        assert!(close(Cycle::Vibrate.pose(1.0 / 48.0, 1.0).dx, 0.004));
        for phase in [0.0, 0.1, 0.25, 0.5, 0.9] {
            assert!(Cycle::Vibrate.pose(phase, 1.0).dx.abs() <= 0.004);
        }
        // Pixel Hop holds its height, then cuts to the next step.
        assert_eq!(
            Cycle::PixelHop.pose(0.1, 1.0).dy,
            Cycle::PixelHop.pose(0.2, 1.0).dy
        );
        assert!(Cycle::PixelHop.pose(0.3, 1.0).dy < 0.0);
        assert!(Cycle::PixelHop.pose(0.5, 1.0).dy < Cycle::PixelHop.pose(0.3, 1.0).dy);
    }
}
