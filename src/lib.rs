//! GOD LUIGI v2.0 brain core + live Skyline input probe.
//!
//! Host builds test the decision core. Switch builds additionally install a
//! Luigi-only fighter-frame probe that attempts a legal short-hop -> Z-Air ->
//! fast-fall input sequence on CPU Luigi.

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
    skyline::println!("[GOD LUIGI] v2 alpha.3.1 live-input probe loaded");
    live::install();
}
