// GOD LUIGI v2 integration contract (NOT compiled by the core crate).
//
// The goal is deliberately narrow: the Switch-specific layer should do only two things:
//   1. Read a truthful FrameSnapshot for the Luigi CPU and its opponent.
//   2. Translate Intent values into NORMAL controller inputs.
//
// Do not change fighter damage, frame data, knockback, motion rate, hitboxes, or status
// directly to fake a combo. Combo steps must succeed or fail through normal gameplay.
//
// Recommended safety architecture:
// - One standalone hook/bridge owns Luigi CPU input application.
// - Do NOT install a second hook on a target already owned by Better AI.
// - Filter to FIGHTER_KIND_LUIGI and CPU-controlled fighters before applying anything.
// - If any snapshot field is unavailable or invalid, return VanillaFallback for that frame.
//
// Intent::ShortHopZairFastFall should be implemented as a small input macro/state machine:
//   tap Jump -> become airborne -> press Grab for Z-Air -> once descending, hold Down
//   -> release inputs on landing. It must abort if Luigi is hit or leaves the expected state.
//
// Combo intents work the same way: execute ordinary inputs, watch actual hit/throw results,
// then feed ConfirmEvent back into GodLuigiBrain. Never assume a hit connected.
