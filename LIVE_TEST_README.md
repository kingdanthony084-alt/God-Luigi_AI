# GOD LUIGI v2 alpha.3 — Live Input Probe

This is the first in-game control milestone.

## What changed
- Added `src/live.rs` (Switch-only).
- CPU Luigi is gated through `app::ai_system::is_input_available_for_entry`.
- The probe attempts a legal controller-input sequence:
  1. one-frame JUMP press (short-hop attempt)
  2. CATCH while airborne (Luigi Z-Air)
  3. down-stick while airborne (fast-fall attempt)
- No fighter status, motion, frame data, damage, or move properties are forced.
- Human Luigi is intended to be untouched.

## IMPORTANT test setup
For this proof-of-life test, temporarily disable Better AI's `plugin.nro` so two runtime AI plugins are not competing for control. You may keep the God Luigi v1.3 PRCs installed.

This build uses Smashline for the per-fighter callback. Your runtime therefore needs the current Smashline hook/plugin dependency appropriate to your Smash setup.

## What success looks like
Every few seconds, when CPU Luigi is grounded in a normal neutral state and not near an obvious outer edge, he should deliberately:

short hop -> Z-Air -> fast-fall -> land

Skyline logs also print probe milestones.

## If it compiles but Luigi ignores the sequence
That is useful evidence: it means a fighter-frame callback is occurring too late to influence the AI command consumption. The next build should move the exact same legal-input sequence into the AI `update_action` hook rather than forcing moves.

## If it crashes
Remove `libgod_luigi_ai.nro` immediately and restore the previous setup. Do not test this live probe alongside Better AI's runtime plugin.
