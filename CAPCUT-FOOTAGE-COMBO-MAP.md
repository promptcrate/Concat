# CapCut footage Combo entries — mapping to Cupcat

Source: `CAPCUT-FIRSTHAND-ANALYSIS.md` Part 5 §(d) (footage animations,
30 Nov 2026, signed-in session). The Combo tab is the footage Animation
popup's third tab — In / Out / **Combo**, no Loop tab. The list below is
every Combo name in Part 5's order (197, not counting None), each mapped
once. Names are factual reporting of observed labels, not copied assets,
templates or artwork.

## Verdicts

- **DIRECT** — the named motion is exactly what an existing `Cycle` in
  `concat_core::motion` does (rotation → Spin, scale swell → Pulse,
  stepped shake → Jitter, lateral drift → Drift, brightness ripple →
  Shimmer, and so on). Wired to that Cycle in the Combo tab.
- **NEW-PRIMITIVE** — no existing Cycle does it, but a new Cycle could be
  written from the engine's existing pose channels alone (`dx`, `dy`,
  `scale`, `rotation`, `opacity`, `stretch_x`, `stretch_y`); the primitive
  is named. None of these is implemented in this stream — they are mapped,
  not built — and none is listed in the Combo tab UI.
- **NOT YET** — no mapping can be made at all yet: the name describes no
  motion and Part 5 observed no behaviour for it. Not a renamed Cycle.
- **IMPOSSIBLE** — the engine lacks the channel the effect needs: real
  blur, glow, colour/tint, particles, 3D, masks, overlays, clones,
  per-pixel warp, pixelation, audio-reactive, reflection, shadow, texture
  or colour grade. The missing channel is named. These are never listed
  in the Combo tab, and never renamed onto a Cycle that is not what they do.

## Counts

- DIRECT (wired in the Combo tab): **25**
- NEW-PRIMITIVE (mapped, implemented: **0** — engine work for a later stream): **21**
- NOT YET: **1**
- IMPOSSIBLE: **150**
- Total Combo names (excl. None): **197**

Three Cycles have no DIRECT Combo name — Sway, Flicker and Breathe — so a
clip wearing one of those (e.g. via a preset) shows no Combo tile picked;
the Combo tab lists Combo-named entries only, and inventing a name for
them would be a renamed Cycle. See `src/crates/concat/src/panes/footage_combo.rs`.

## The Combo tab's list (DIRECT only, Part 5 order)

| # | Combo name | Cycle | Note |
|---:|---|---|---|
| 0 | Pulse Circle | Pulse |  |
| 1 | Soft Glimmer | Shimmer |  |
| 2 | Spin | Spin | Part 5 applied Spin (Combo) with Slide Right (In) still on; the rotation was not clearly visible in stills, so this maps by name and by what Cycle::Spin does, not by confirmed playback. |
| 3 | Panel Slide | Drift | Whole-frame lateral slide; Drift is sinusoidal, not a one-way wrapping slide. |
| 4 | Wavering Bump | Wiggle |  |
| 5 | Foil Shimmer | Shimmer |  |
| 6 | Ripple Settle | Pulse | Swell-and-settle reads as Pulse; the travelling ring half is not reproduced. |
| 7 | Highspeed Slide | Drift | Lap sets the speed; Drift's travel is small (±0.02 frame). |
| 8 | Spin Loop | Spin |  |
| 9 | Sparkle Shine | Shimmer | Brightness shimmer only; discrete sparkles are not reproduced. |
| 10 | Rotate Out | Spin | Continuous rotation in the Combo slot; the 'out' (exit) half is not reproduced. |
| 11 | Motion Shake | Jitter |  |
| 12 | Rhythmic Zoom | Pulse | Scale swell; beat-sync (audio) half is not reproduced. |
| 13 | Radiant Pulse | Pulse | Scale pulse; the radiance/brightness half is not reproduced. |
| 14 | Radial Beat | Heartbeat | Beat; the expanding-ring half is not reproduced. |
| 15 | Nanogram Tremor | Jitter |  |
| 16 | Vertical Pull | Float | Vertical bob; a one-way pull is not reproduced — Float oscillates. |
| 17 | Ripple Shock | Pulse | Sudden swell; the ring shockwave half is not reproduced. |
| 18 | Ripple Pulse | Pulse | Swell; the ring half is not reproduced. |
| 19 | Pump Closer | Pulse | Scale swell toward the viewer. |
| 20 | Nanogram Shift | Drift | Tiny lateral shift. |
| 21 | Buzz Quake | Jitter |  |
| 22 | Dynamic Shake II | Jitter |  |
| 23 | Realign Slide | Drift | Slide back into place; Drift oscillates rather than settling. |
| 24 | Slide Loop | Drift | Continuous lateral drift; a wrapping one-way slide is not reproduced. |

## Full mapping (all 197, Part 5 order)

| # | Combo name | Verdict | Maps to / primitive / missing channel |
|---:|---|---|---|
| 1 | Prism Sparkles | IMPOSSIBLE | colour (prism refraction) + particles (sparkles) |
| 2 | Pulse Circle | DIRECT | Cycle::Pulse |
| 3 | Ring Ripple | IMPOSSIBLE | per-pixel ripple (travelling ring wave across the picture) |
| 4 | Cyan Ring Widen | IMPOSSIBLE | ring overlay + colour (cyan tint) |
| 5 | Funhouse mirror 1 | IMPOSSIBLE | per-pixel warp (mirror distortion) |
| 6 | Cyan Shockwave | IMPOSSIBLE | per-pixel warp (shockwave) + colour (cyan tint) |
| 7 | Data Melt | IMPOSSIBLE | per-pixel warp (melt) |
| 8 | Pixel Sharpen | IMPOSSIBLE | pixelation/sharpen shader |
| 9 | Saturated Flash | IMPOSSIBLE | colour (saturation) |
| 10 | Diamond Iris | IMPOSSIBLE | mask (diamond iris) |
| 11 | Soft Glimmer | DIRECT | Cycle::Shimmer |
| 12 | Electric Arcs | IMPOSSIBLE | overlay (electric arc graphics) |
| 13 | 3D card 2 | IMPOSSIBLE | 3D perspective |
| 14 | Gold Glow Arc | IMPOSSIBLE | glow + colour (gold) |
| 15 | Gold Line Fade | IMPOSSIBLE | overlay (gold line graphic) + colour |
| 16 | Diamond Close | IMPOSSIBLE | mask (diamond closing) |
| 17 | Traffic Frame | IMPOSSIBLE | overlay (frame graphic) |
| 18 | Polaroid Pop | IMPOSSIBLE | overlay (polaroid frame) |
| 19 | Polaroid Fan | IMPOSSIBLE | overlay (polaroid frames) |
| 20 | Grid Grow | IMPOSSIBLE | overlay (grid graphic) |
| 21 | Spin | DIRECT | Cycle::Spin — Part 5 applied Spin (Combo) with Slide Right (In) still on; the rotation was not clearly visible in stills, so this maps by name and by what Cycle::Spin does, not by confirmed playback. |
| 22 | Ring Slice Zoom | IMPOSSIBLE | mask (ring + slice) |
| 23 | Panel Slide | DIRECT | Cycle::Drift — Whole-frame lateral slide; Drift is sinusoidal, not a one-way wrapping slide. |
| 24 | Gold Ray Flash | IMPOSSIBLE | glow + colour (gold rays) |
| 25 | Wavering Bump | DIRECT | Cycle::Wiggle |
| 26 | Starburst Beam | IMPOSSIBLE | glow (beam overlay) |
| 27 | Star Ray Flash | IMPOSSIBLE | glow (rays) |
| 28 | Gold Star Rays | IMPOSSIBLE | glow + colour (gold rays) |
| 29 | Tile Flip | NEW-PRIMITIVE | FlipCycle — Repeating card flip as a stretch_x oscillation through zero. |
| 30 | Polaroid Line | IMPOSSIBLE | overlay (polaroid frame) |
| 31 | Parallel Ripple | IMPOSSIBLE | per-pixel ripple |
| 32 | Foil Shimmer | DIRECT | Cycle::Shimmer |
| 33 | Dissonant Slam | NEW-PRIMITIVE | SlamCycle — Sharp scale punch; Pulse is a gentle swell, not a slam. |
| 34 | Ripple Settle | DIRECT | Cycle::Pulse — Swell-and-settle reads as Pulse; the travelling ring half is not reproduced. |
| 35 | Strip Assemble | IMPOSSIBLE | panel-split (assembling strips) |
| 36 | Marble Dissolve | IMPOSSIBLE | texture (marble) |
| 37 | Highspeed Slide | DIRECT | Cycle::Drift — Lap sets the speed; Drift's travel is small (±0.02 frame). |
| 38 | Water Warp | IMPOSSIBLE | per-pixel warp |
| 39 | Fold Smooth | IMPOSSIBLE | 3D (fold) |
| 40 | Slanted Fold | IMPOSSIBLE | 3D (fold) |
| 41 | Show Off | NOT YET | The name describes no motion, and Part 5 observed no behaviour for it; nothing can be mapped from the name alone. |
| 42 | Wavy Fold | IMPOSSIBLE | 3D (fold) |
| 43 | Star Ring Bloom | IMPOSSIBLE | glow (bloom) |
| 44 | Iridescent Fade | IMPOSSIBLE | colour (iridescence) |
| 45 | Spin Loop | DIRECT | Cycle::Spin |
| 46 | Cube Band Split | IMPOSSIBLE | 3D (cube) + mask (split) |
| 47 | Audio Bars Rise | IMPOSSIBLE | audio-reactive |
| 48 | Tile Spread | IMPOSSIBLE | panel-split (tiles as pieces) |
| 49 | Shaky Flash-up | NEW-PRIMITIVE | ShakeFlash — Stepped jitter + opacity flash composite. |
| 50 | Foil Dissolve | IMPOSSIBLE | texture (foil) |
| 51 | Fractured Split | IMPOSSIBLE | mask (fracture/split) |
| 52 | Film Texture | IMPOSSIBLE | texture (film grain overlay) |
| 53 | Clone Array | IMPOSSIBLE | clone |
| 54 | Electric Frame | IMPOSSIBLE | glow (electric frame overlay) |
| 55 | Cyan Grid Split | IMPOSSIBLE | overlay (grid) + mask (split) + colour (cyan) |
| 56 | Light Grid Fade | IMPOSSIBLE | overlay (grid graphic) |
| 57 | Spin Zoom | NEW-PRIMITIVE | SpinZoom — Rotation + scale swell composite. |
| 58 | Panels Open | IMPOSSIBLE | panel-split |
| 59 | Neon Orbit | IMPOSSIBLE | glow (neon; the orbit motion alone would be circular drift, but the neon is the effect) |
| 60 | Laser Ray Flash | IMPOSSIBLE | glow (laser beam) |
| 61 | Slice Shrink | IMPOSSIBLE | mask (slice) |
| 62 | Rainbow Glow | IMPOSSIBLE | glow + colour (rainbow) |
| 63 | Vortex Unwind | NEW-PRIMITIVE | VortexUnwind — Rotation + scale unwind composite. |
| 64 | Pink Neon Rays | IMPOSSIBLE | glow + colour (pink neon) |
| 65 | 3D Panel Flip | IMPOSSIBLE | 3D (panel flip) |
| 66 | Pink Laser Rays | IMPOSSIBLE | glow + colour (pink laser) |
| 67 | Neon Rays Glow | IMPOSSIBLE | glow (neon rays) |
| 68 | Spark Ring | IMPOSSIBLE | particles (spark ring) |
| 69 | Prism Page Flip | IMPOSSIBLE | 3D (page flip) + colour (prism) |
| 70 | Pixel Dissolve | IMPOSSIBLE | pixelation |
| 71 | Right Turn | NEW-PRIMITIVE | StepTurn — Stepped quarter-turns; Spin turns whole laps continuously. |
| 72 | Pixel Halo Fade | IMPOSSIBLE | pixelation + glow (halo) |
| 73 | Replica Slide | IMPOSSIBLE | clone (replica) |
| 74 | Orbit Ring Fade | IMPOSSIBLE | overlay (ring graphic) |
| 75 | Sparkle Rings | IMPOSSIBLE | particles (sparkles) |
| 76 | Twinkle Spiral | NEW-PRIMITIVE | TwinkleSpiral — Rotation + opacity shimmer composite. |
| 77 | Smartphone 1 | IMPOSSIBLE | overlay (phone frame) |
| 78 | Sparkle Scatter | IMPOSSIBLE | particles (sparkles) |
| 79 | Spiral Settle | NEW-PRIMITIVE | SpiralSettle — Rotation decaying to rest over the lap. |
| 80 | Blue Star Trail | IMPOSSIBLE | particles (star trail) |
| 81 | Puzzle Shuffle | IMPOSSIBLE | panel-split (puzzle pieces) |
| 82 | Pink Star Trail | IMPOSSIBLE | particles (star trail) |
| 83 | Sparkle Shine | DIRECT | Cycle::Shimmer — Brightness shimmer only; discrete sparkles are not reproduced. |
| 84 | Neon Split | IMPOSSIBLE | glow (neon) + mask (split) |
| 85 | Rotate Out | DIRECT | Cycle::Spin — Continuous rotation in the Combo slot; the 'out' (exit) half is not reproduced. |
| 86 | Cyan Scan Sweep | IMPOSSIBLE | overlay (scan line) + colour (cyan) |
| 87 | Laser Line Drop | IMPOSSIBLE | glow (laser line) |
| 88 | Glitch Column | NEW-PRIMITIVE | GlitchShift — Stepped horizontal displacement; the RGB-split half has no channel. |
| 89 | Crystal 1 | IMPOSSIBLE | colour (crystal refraction) |
| 90 | Blue Scan Line | IMPOSSIBLE | overlay (scan line) + colour (blue) |
| 91 | Glowing Tear | IMPOSSIBLE | glow + mask (tear/split) |
| 92 | Jelly Resistance | NEW-PRIMITIVE | JellyCycle — Elastic stretch oscillation with overshoot. |
| 93 | Glitch Stripe | NEW-PRIMITIVE | GlitchShift — Stepped horizontal displacement; the RGB-split half has no channel. |
| 94 | Sparkler Burst | IMPOSSIBLE | particles (burst) |
| 95 | Soft Reflection | IMPOSSIBLE | reflection (mirrored picture) |
| 96 | Capsule Expand | IMPOSSIBLE | mask (capsule) |
| 97 | Dot Grid Fade | IMPOSSIBLE | overlay (dot grid) |
| 98 | Radial Opening | IMPOSSIBLE | mask (radial iris) |
| 99 | Hologram Rings | IMPOSSIBLE | glow + colour (hologram) |
| 100 | Dispersion | IMPOSSIBLE | colour (chromatic dispersion) |
| 101 | Hologram Loops | IMPOSSIBLE | glow + colour (hologram) |
| 102 | Warm Beam Sweep | IMPOSSIBLE | glow (beam) |
| 103 | Motion Streak | IMPOSSIBLE | blur (motion-blur trail) |
| 104 | Flower Expand | IMPOSSIBLE | overlay (flower graphic) |
| 105 | Zoom In Blur | IMPOSSIBLE | blur |
| 106 | Shadow Flash | IMPOSSIBLE | shadow (drop shadow) |
| 107 | Motion Shake | DIRECT | Cycle::Jitter |
| 108 | Plank Combo | IMPOSSIBLE | panel-split (planks) |
| 109 | Twirl Blur | IMPOSSIBLE | blur |
| 110 | Rhythmic Zoom | DIRECT | Cycle::Pulse — Scale swell; beat-sync (audio) half is not reproduced. |
| 111 | Burning Wings | IMPOSSIBLE | particles (fire) |
| 112 | Glass Grids | IMPOSSIBLE | per-pixel warp (glass refraction) + overlay (grid) |
| 113 | Blazing Halo | IMPOSSIBLE | glow + particles (fire halo) |
| 114 | Flame Swirl | IMPOSSIBLE | particles (fire) |
| 115 | Sparkle Fade | IMPOSSIBLE | particles (sparkles) |
| 116 | Cubes Reformation | IMPOSSIBLE | 3D (cubes) |
| 117 | House Outline | IMPOSSIBLE | overlay (house graphic) |
| 118 | Cat Frame Fade | IMPOSSIBLE | overlay (frame graphic) |
| 119 | Radiant Pulse | DIRECT | Cycle::Pulse — Scale pulse; the radiance/brightness half is not reproduced. |
| 120 | Motion Gallery | IMPOSSIBLE | panel-split (gallery of panels) |
| 121 | Thread Lattice | IMPOSSIBLE | overlay (lattice graphic) |
| 122 | Gold Mechanics | IMPOSSIBLE | overlay (mechanical graphics) + colour (gold) |
| 123 | Vertical Split | IMPOSSIBLE | mask (split) |
| 124 | Quicky Array | IMPOSSIBLE | clone (array) |
| 125 | Graffiti Lines | IMPOSSIBLE | overlay (graffiti graphics) |
| 126 | Cross Squeeze | NEW-PRIMITIVE | SqueezeCycle — stretch_x/stretch_y squeeze oscillation. |
| 127 | Flash Replicate | IMPOSSIBLE | clone (replicate) |
| 128 | Vertical Divide | IMPOSSIBLE | mask (divide) |
| 129 | Cross Break | IMPOSSIBLE | mask (break/split) |
| 130 | Rocket Reveal | IMPOSSIBLE | overlay (rocket graphic) |
| 131 | Radial Beat | DIRECT | Cycle::Heartbeat — Beat; the expanding-ring half is not reproduced. |
| 132 | Umbrella Drop | IMPOSSIBLE | overlay (umbrella graphic) |
| 133 | Teapot Zoom | IMPOSSIBLE | overlay (teapot graphic) |
| 134 | Cloud Reveal | IMPOSSIBLE | overlay (cloud graphic) |
| 135 | Rotate Stretch | NEW-PRIMITIVE | RotateStretch — Rotation + stretch composite. |
| 136 | Crown Zoom | IMPOSSIBLE | overlay (crown graphic) |
| 137 | Voxel Smear | IMPOSSIBLE | pixelation (voxel) |
| 138 | 8bit Squeeze | IMPOSSIBLE | pixelation (8-bit) |
| 139 | Flash Strips | IMPOSSIBLE | panel-split (strips) |
| 140 | Nanogram Tremor | DIRECT | Cycle::Jitter |
| 141 | Failed Mitosis | IMPOSSIBLE | clone (mitosis/splitting) |
| 142 | Liquid Stretch | NEW-PRIMITIVE | LiquidStretch — Slow stretch_x/stretch_y oscillation. |
| 143 | View Unroll | IMPOSSIBLE | mask (unroll reveal) |
| 144 | Liquid Warp | IMPOSSIBLE | per-pixel warp |
| 145 | Vertical Pull | DIRECT | Cycle::Float — Vertical bob; a one-way pull is not reproduced — Float oscillates. |
| 146 | Swirl Twitch | NEW-PRIMITIVE | SwirlTwitch — Rotation + stepped jitter composite. |
| 147 | Panel Loop | IMPOSSIBLE | panel-split |
| 148 | Flash Flip | NEW-PRIMITIVE | FlashFlip — Opacity flash + stretch flip composite. |
| 149 | Tilted Blur | IMPOSSIBLE | blur |
| 150 | Ripple Shock | DIRECT | Cycle::Pulse — Sudden swell; the ring shockwave half is not reproduced. |
| 151 | Prom Lighting | IMPOSSIBLE | glow (lighting overlay) |
| 152 | Trippy Checkerboard | IMPOSSIBLE | overlay (checkerboard graphic) |
| 153 | Ripple Pulse | DIRECT | Cycle::Pulse — Swell; the ring half is not reproduced. |
| 154 | Twist Slots | IMPOSSIBLE | panel-split (slots as pieces) |
| 155 | Diamond Zoom | IMPOSSIBLE | mask (diamond) |
| 156 | Pump Blink | NEW-PRIMITIVE | PumpBlink — Scale pump + opacity blink composite. |
| 157 | Grille Shadow | IMPOSSIBLE | overlay (grille graphic) + shadow |
| 158 | Blue Beam Swipe | IMPOSSIBLE | glow (beam) + colour (blue) |
| 159 | Shatters Reform | IMPOSSIBLE | panel-split (shattering fragments) |
| 160 | Pump Closer | DIRECT | Cycle::Pulse — Scale swell toward the viewer. |
| 161 | Noir Beat | IMPOSSIBLE | colour grade (noir) |
| 162 | Exposure Tilt | IMPOSSIBLE | colour grade (exposure) |
| 163 | Nanogram Shift | DIRECT | Cycle::Drift — Tiny lateral shift. |
| 164 | Split Stretch | IMPOSSIBLE | mask (split) |
| 165 | Fiery Gas | IMPOSSIBLE | particles (fire/gas) |
| 166 | Wavy Warp | IMPOSSIBLE | per-pixel warp |
| 167 | Bisect Domino 1 | IMPOSSIBLE | mask (bisect/split) |
| 168 | Buzz Quake | DIRECT | Cycle::Jitter |
| 169 | Orb Warp | IMPOSSIBLE | per-pixel warp |
| 170 | Winged Stacks | IMPOSSIBLE | overlay (wings graphic) + panel-split (stacks) |
| 171 | Dynamic Shake II | DIRECT | Cycle::Jitter |
| 172 | Plank Tap | IMPOSSIBLE | panel-split (planks) |
| 173 | Plank Wave | IMPOSSIBLE | panel-split (planks) |
| 174 | Hazy Wobbly | IMPOSSIBLE | blur (haze) |
| 175 | Mismatch Slice | IMPOSSIBLE | mask (slice) |
| 176 | Copy Pop-Up | IMPOSSIBLE | clone (copy) |
| 177 | Scrape Zoom | IMPOSSIBLE | mask (scrape wipe) |
| 178 | Bulging Blur | IMPOSSIBLE | blur |
| 179 | Arch Door | IMPOSSIBLE | overlay (door graphic) + mask |
| 180 | Realign Turn | NEW-PRIMITIVE | StepTurn — Stepped turn back to rest. |
| 181 | Blur To Clear | IMPOSSIBLE | blur |
| 182 | Un-Smear | IMPOSSIBLE | blur (smear) |
| 183 | Realign Slide | DIRECT | Cycle::Drift — Slide back into place; Drift oscillates rather than settling. |
| 184 | Tidal Strips | IMPOSSIBLE | panel-split (strips) |
| 185 | Strip Wave | IMPOSSIBLE | panel-split (strips) |
| 186 | Grainy Blur | IMPOSSIBLE | blur |
| 187 | Panel Docking | IMPOSSIBLE | panel-split |
| 188 | Defocus Flare | IMPOSSIBLE | blur (defocus) + glow (flare) |
| 189 | Elastic Whirl | NEW-PRIMITIVE | ElasticWhirl — Elastic scale ring + rotation composite. |
| 190 | Stretch | NEW-PRIMITIVE | StretchCycle — stretch_x/stretch_y oscillation. |
| 191 | Blind Wipes | IMPOSSIBLE | mask (wipe) |
| 192 | Split Cut | IMPOSSIBLE | mask (split) |
| 193 | Spawn Stack | IMPOSSIBLE | clone (spawn) |
| 194 | Glow Fountain | IMPOSSIBLE | glow + particles (fountain) |
| 195 | Four Cards | IMPOSSIBLE | overlay (card graphics) |
| 196 | Slide Loop | DIRECT | Cycle::Drift — Continuous lateral drift; a wrapping one-way slide is not reproduced. |
| 197 | Sudden Thrust | NEW-PRIMITIVE | ThrustCycle — Repeated stepped dx push. |

## Honest limits (from Part 5, not re-derived)

- **Combo + In combine: unconfirmed.** Spin (Combo) was applied with Slide
  Right (In) still on; the rotation was not clearly visible in stills.
  Presets set enter + exit + combo together, but nothing here assumes the
  two show at once in playback; a later verdict can drop a slot from a
  preset by setting it to `None` without touching the model, the inspector
  or the panel.
- **Out exits were not frozen in playback** (they happen at the clip end);
  Out behaviours are name-derived, not observed playback.
- **Stills are an inference.** No image/still was on the CapCut timeline in
  Part 5, so a still using the same In/Out/Combo popup as a video clip is
  an inference, not an observation — marked as such in the panel code.
- **Duration.** CapCut's footage popup has ONE 'In and out motion duration'
  control (default 0.5 s, set after a tile click sticks); Cupcat keeps
  separate in/out steppers plus a lap/amount for the Combo slot — a known
  difference, not a bug.
- **Thumbnails.** CapCut's footage thumbnails are sample still photos, never
  the user's clip. Cupcat's MotionCards already play on the clip's own
  thumbnail, which exceeds that; the Combo tiles keep the clip thumbnail.

