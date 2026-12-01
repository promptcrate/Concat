#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# SPDX-FileCopyrightText: 2026 Jareer Abdullah
#
# Copies the effect cards a run of Concat drew on a real GPU into
# src/crates/concat/cards/, one <package id>.jpg each, which the binary
# carries: what a shelf shows until a machine has drawn its own (#416).
# A transition's animated frames go beside them, into cards/frames/ as
# <package id>-f<NN>.jpg, which the binary carries too: what the
# transitions shelf plays from the first launch, before the machine's
# own card round has drawn any frames.
#
# Run the app once on the build being bundled, let the Effects, Filters
# and Transitions shelves fill in, quit, then run this. With no argument it
# reads the card folder of this machine's app data.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/src/crates/concat/cards"
case "$(uname -s)" in
  Darwin) default="$HOME/Library/Application Support/app.concat.editor/cards" ;;
  Linux) default="${XDG_DATA_HOME:-$HOME/.local/share}/app.concat.editor/cards" ;;
  *) default="${LOCALAPPDATA:-}/app.concat.editor/cards" ;;
esac
from="${1:-$default}"
[ -d "$from" ] || { echo "no card folder at $from" >&2; exit 1; }

mkdir -p "$out"
rm -f "$out"/*.jpg
count=0
for card in "$from"/*-????????????????.jpg; do
  [ -f "$card" ] || continue
  name="$(basename "$card")"
  id="${name%-*}"
  # Only the built-ins: a user's own package has no folder here.
  [ -d "$root/src/crates/concat-effects/packages/$id" ] || continue
  cp "$card" "$out/$id.jpg"
  count=$((count + 1))
done
echo "bundled $count cards into $out ($(du -sh "$out" | cut -f1))"

# A transition's frames, drawn by the same round beside its still:
# <id>-<16 hex>-f<NN>.jpg in the card folder, <id>-f<NN>.jpg in the
# bundle. The stills' glob above cannot match one - a frame ends in
# -f<NN>.jpg, not in a 16-hex fingerprint - so this loop is its own.
mkdir -p "$out/frames"
rm -f "$out/frames"/*.jpg
frames=0
for frame in "$from"/*-????????????????-f[0-9][0-9].jpg; do
  [ -f "$frame" ] || continue
  name="$(basename "$frame")"
  step="${name##*-f}"
  step="${step%.jpg}"
  base="${name%-f??.jpg}"
  id="${base%-????????????????}"
  # Only the built-ins: a user's own package has no folder here.
  [ -d "$root/src/crates/concat-effects/packages/$id" ] || continue
  cp "$frame" "$out/frames/$id-f$step.jpg"
  frames=$((frames + 1))
done
echo "bundled $frames transition frames into $out/frames"
