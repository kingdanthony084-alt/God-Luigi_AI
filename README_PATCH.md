# GOD LUIGI v2 alpha.3.1 — Smashline API Fix

This patch fixes the three compiler errors from alpha.3:

1. Replaces the removed `#[smashline::fighter_frame_callback]` macro with the current:
   `smashline::Agent::new("luigi").on_line(smashline::Main, callback).install()`
2. Replaces the removed `install_agent_frame_callbacks!` macro.
3. Removes `.is_null()` from the BattleObjectModuleAccessor reference.

Upload/replace:
- `Cargo.toml`
- `src/lib.rs`
- `src/live.rs`

Keep your existing:
- `src/brain.rs`
- `src/combo.rs`
- `src/model.rs`
- workflow file
- PRCs

Then commit to `v2-brain-alpha` and let GitHub Actions run again.
