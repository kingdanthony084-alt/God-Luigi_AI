//! GOD LUIGI v2.0 brain core + Skyline plugin bootstrap.
//!
//! The decision core is host-testable. The Switch build currently boots as a
//! Skyline plugin and logs its presence; live CPU input injection is intentionally
//! isolated behind the adapter contract until the game-facing implementation is
//! validated.

pub mod brain;
pub mod combo;
pub mod model;

pub use brain::{BrainMode, GodLuigiBrain};
pub use combo::{ComboRoute, ComboState, ComboStep};
pub use model::*;

#[cfg(target_arch = "aarch64")]
#[skyline::main(name = "god_luigi_ai")]
pub fn skyline_main() {
    skyline::println!("[GOD LUIGI] v2 brain bootstrap loaded");
}
