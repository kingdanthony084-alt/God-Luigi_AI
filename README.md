# GOD LUIGI AI

Goal: make Luigi's Super Smash Bros. Ultimate CPU behave like a highly optimized human Luigi rather than a generic Level 9 CPU.

## Current status — v2.0 Brain Alpha

This branch contains the host-tested decision core and a Skyline NRO **bootstrap**. GitHub Actions is configured to compile `libgod_luigi_ai.nro`.

The NRO bootstrap currently only proves that the Skyline plugin toolchain and project structure build/load. The game-facing adapter that reads live fighter state and applies Luigi CPU controller inputs is the next implementation milestone; it is intentionally not faked here.

### Brain features already represented

- Neutral / Combo / Advantage / Disadvantage / LedgeTrap / PostStockTaunt states
- center-stage and Fireball/Z-Air neutral priorities
- deliberate short-hop Z-Air + fast-fall intent
- reduced panic-airdodge behavior
- opponent habit counters
- confirm-gated human Luigi combo routes
- post-stock taunt personality
- v1.3 Luigi AI PRCs in `romfs/fighter/luigi/ai/param/`

## GitHub Actions

Every push runs host checks and attempts a Skyline release build. A successful `Build Skyline NRO` job uploads `libgod_luigi_ai.nro` as the `god-luigi-ai-nro` artifact.

## Safety rule for runtime integration

Do not install another plugin that hooks the same Better AI action functions while testing the standalone runtime. The v2 direction is Luigi-specific control that does not depend on Better AI's `plugin.nro`.
