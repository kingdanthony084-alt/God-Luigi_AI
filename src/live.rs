//! First live GOD LUIGI input probe.
//!
//! This intentionally does NOT force fighter statuses or motions. It uses the
//! game's AI input functions to submit ordinary button/stick inputs. The first
//! milestone is deliberately narrow: CPU Luigi should periodically perform a
//! one-frame jump press, aerial grab (Z-Air), then hold down to fast-fall.

use smash::app::{self, lua_bind::*};
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use smash::phx::Vector2f;

#[repr(C)]
struct LuaState {
    _private: [u8; 0],
}

#[repr(transparent)]
#[derive(Clone, Copy)]
struct ControlPadButton(i32);

impl ControlPadButton {
    const JUMP: Self = Self(0x4);
    const CATCH: Self = Self(0x10);
}

mod ai_ffi {
    use super::{ControlPadButton, LuaState, Vector2f};

    unsafe extern "C" {
        #[link_name = "_ZN3app9ai_system10add_buttonEP9lua_StateNS_20ControlPadButtonKindE"]
        pub fn add_button(state: *mut LuaState, button: ControlPadButton);

        #[link_name = "_ZN3app9ai_system13add_stick_absEP9lua_StateRKN3phx8Vector2fE"]
        pub fn add_stick_abs(state: *mut LuaState, stick: *const Vector2f);

        #[link_name = "_ZN3app9ai_system28is_input_available_for_entryEP9lua_State"]
        pub fn is_input_available_for_entry(state: *mut LuaState) -> bool;

        #[link_name = "_ZN3app9ai_system11reset_stickEP9lua_State"]
        pub fn reset_stick(state: *mut LuaState);

        #[link_name = "_ZN3app9ai_system18set_action_id_noneEP9lua_State"]
        pub fn set_action_id_none(state: *mut LuaState);
    }
}

// One slot per possible fighter entry.
static mut PHASE: [u8; 8] = [0; 8];
static mut PHASE_FRAME: [u8; 8] = [0; 8];
static mut COOLDOWN: [u16; 8] = [0; 8];

#[inline]
unsafe fn reset_sequence(entry: usize, cooldown: u16) {
    PHASE[entry] = 0;
    PHASE_FRAME[entry] = 0;
    COOLDOWN[entry] = cooldown;
}

#[inline]
unsafe fn prepare_input(state: *mut LuaState) {
    // Drop the current stock-AI action selection for this probe frame and clear
    // its stick. We do not disable command tables globally or alter statuses.
    ai_ffi::set_action_id_none(state);
    ai_ffi::reset_stick(state);
}

#[inline]
unsafe fn neutral_ground_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_WAIT
        || status == *FIGHTER_STATUS_KIND_WALK
        || status == *FIGHTER_STATUS_KIND_DASH
        || status == *FIGHTER_STATUS_KIND_RUN
        || status == *FIGHTER_STATUS_KIND_TURN
}

#[inline]
unsafe fn unsafe_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_DEAD
        || status == *FIGHTER_STATUS_KIND_REBIRTH
        || status == *FIGHTER_STATUS_KIND_ENTRY
        || status == *FIGHTER_STATUS_KIND_DAMAGE
        || status == *FIGHTER_STATUS_KIND_DAMAGE_AIR
        || status == *FIGHTER_STATUS_KIND_DAMAGE_FLY
        || status == *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL
        || status == *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR
}

#[smashline::fighter_frame_callback]
fn god_luigi_live_probe(fighter: &mut L2CFighterCommon) {
    unsafe {
        let boma = app::sv_system::battle_object_module_accessor(fighter.lua_state_agent);
        if boma.is_null() || app::utility::get_kind(boma) != *FIGHTER_KIND_LUIGI {
            return;
        }

        let entry = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID) as usize;
        if entry >= 8 {
            return;
        }

        let state = fighter.lua_state_agent as *mut LuaState;

        // This game function is our CPU gate: if the AI input layer is not
        // available for this entry, do absolutely nothing. Human Luigi should
        // therefore never enter the probe sequence.
        if !ai_ffi::is_input_available_for_entry(state) {
            reset_sequence(entry, 0);
            return;
        }

        let status = StatusModule::status_kind(boma);
        let situation = StatusModule::situation_kind(boma);

        if unsafe_status(status) {
            reset_sequence(entry, 90);
            return;
        }

        if COOLDOWN[entry] > 0 && PHASE[entry] == 0 {
            COOLDOWN[entry] -= 1;
            return;
        }

        match PHASE[entry] {
            0 => {
                // Keep the proof-of-life sequence away from the obvious outer
                // edges. This is not a final stage model; it is just a probe.
                let x = PostureModule::pos_x(boma);
                if situation == *SITUATION_KIND_GROUND
                    && neutral_ground_status(status)
                    && x.abs() < 35.0
                {
                    prepare_input(state);
                    ai_ffi::add_button(state, ControlPadButton::JUMP);
                    PHASE[entry] = 1;
                    PHASE_FRAME[entry] = 0;
                    skyline::println!("[GOD LUIGI] probe: short-hop input started (entry {})", entry);
                }
            }
            1 => {
                PHASE_FRAME[entry] = PHASE_FRAME[entry].saturating_add(1);
                prepare_input(state);

                // The jump button was only submitted on the previous frame;
                // releasing it immediately is what makes this a short-hop
                // attempt instead of a held/full-hop input.
                if situation == *SITUATION_KIND_AIR {
                    ai_ffi::add_button(state, ControlPadButton::CATCH);
                    PHASE[entry] = 2;
                    PHASE_FRAME[entry] = 0;
                    skyline::println!("[GOD LUIGI] probe: Z-Air input submitted (entry {})", entry);
                } else if PHASE_FRAME[entry] > 10 {
                    reset_sequence(entry, 120);
                }
            }
            2 => {
                PHASE_FRAME[entry] = PHASE_FRAME[entry].saturating_add(1);
                prepare_input(state);

                // Repeat catch very briefly so the probe is robust to callback
                // timing without turning it into a long held input.
                if PHASE_FRAME[entry] <= 2 {
                    ai_ffi::add_button(state, ControlPadButton::CATCH);
                }

                if PHASE_FRAME[entry] >= 4 {
                    let down = Vector2f { x: 0.0, y: -1.0 };
                    ai_ffi::add_stick_abs(state, &down);
                    PHASE[entry] = 3;
                    PHASE_FRAME[entry] = 0;
                    skyline::println!("[GOD LUIGI] probe: fast-fall stick submitted (entry {})", entry);
                }
            }
            3 => {
                PHASE_FRAME[entry] = PHASE_FRAME[entry].saturating_add(1);
                prepare_input(state);

                if situation == *SITUATION_KIND_AIR {
                    let down = Vector2f { x: 0.0, y: -1.0 };
                    ai_ffi::add_stick_abs(state, &down);
                }

                if situation == *SITUATION_KIND_GROUND && PHASE_FRAME[entry] >= 2 {
                    skyline::println!("[GOD LUIGI] probe: sequence landed (entry {})", entry);
                    reset_sequence(entry, 150);
                } else if PHASE_FRAME[entry] > 45 {
                    reset_sequence(entry, 150);
                }
            }
            _ => reset_sequence(entry, 120),
        }
    }
}

pub fn install() {
    smashline::install_agent_frame_callbacks!(god_luigi_live_probe);
    skyline::println!("[GOD LUIGI] Luigi-only live probe callback installed");
}
