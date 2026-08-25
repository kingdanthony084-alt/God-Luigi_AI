//! GOD LUIGI v2.0 brain core + direct AI-context hook.
//!
//! Host builds test the decision core. Switch builds hook
//! L2CFighterAIModeBase::update_action and operate on the real AI Lua state.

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
    skyline::println!("[GOD LUIGI] v2 alpha.4.1 loading");
    live::install();
}
