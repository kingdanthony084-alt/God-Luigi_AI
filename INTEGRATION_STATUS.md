# Runtime integration status

## Complete
- host-testable state machine
- confirm-gated combo engine
- PRC fallback layer
- Skyline crate/bootstrap entrypoint
- GitHub Actions NRO build job

## Next
1. Identify Luigi CPU and opponent safely from a fighter-frame context.
2. Translate live game values into `FrameSnapshot`.
3. Translate `Intent` into legal stick/button inputs.
4. Apply only to CPU-controlled Luigi.
5. Add input sequencing for short-hop -> Z-Air -> fast-fall and combo steps.
6. Detect hit/grab confirmations from live status/damage transitions.
7. Test without Better AI `plugin.nro` to avoid duplicate AI hooks.
