# GOD LUIGI v2 alpha.4 — Direct AI Context Hook

This replaces the crashing alpha.3.x fighter-frame approach.

## Why this is different

alpha.3.x incorrectly handed `L2CFighterCommon::lua_state_agent` to `app::ai_system`.
alpha.4 instead hooks:

`L2CFighterAIModeBase::update_action`

and retrieves the Lua state from the real AI mode object before touching AI inputs.

The hook also:

- calls the original Nintendo AI first;
- ignores the first 90 AI update ticks;
- only acts when `fighter_kind == Luigi`;
- checks that the AI input layer is available;
- refuses to install if the target already looks Skyline-hooked;
- performs no file I/O in the hot hook.

## Upload these files to `v2-brain-alpha`

Replace:

- `Cargo.toml`
- `src/lib.rs`
- `src/live.rs`

Keep:

- `src/brain.rs`
- `src/combo.rs`
- `src/model.rs`
- `.github/workflows/build.yml`
- Luigi v1.3 PRCs

## First test

Do NOT run the original Better AI `plugin.nro` at the same time.

Install the NRO produced by GitHub Actions, start a Level 9 CPU Luigi match, and watch for:

short hop -> Z-Air -> fast-fall

The probe has a long cooldown and only starts from a grounded neutral state near center stage.

If the matchup screen still crashes, remove this NRO immediately and report exactly where it crashed. If the match loads but Luigi behaves normally, the hook is stable and the next issue is writeback/input timing rather than context validity.
