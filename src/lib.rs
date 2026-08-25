//! GOD LUIGI v2.0 brain core + live SSBU AI-context adapter.

pub mod brain;
pub mod combo;
pub mod model;

pub use brain::{BrainMode, GodLuigiBrain};
pub use combo::{ComboRoute, ComboState, ComboStep};
pub use model::*;

#[cfg(target_arch = "aarch64")]
mod live;

#[cfg(target_arch = "aarch64")]
#[skyline::main(name = "god_luigi_ai")]
pub fn skyline_main() {
    skyline::println!("[GOD LUIGI] v2 alpha.5 HUMAN CORE loading");
    live::install();
}
