//! GOD LUIGI v2 alpha.4 — direct AI update_action probe.
//!
//! Important differences from alpha.3.x:
//! - Hooks L2CFighterAIModeBase::update_action directly.
//! - Extracts the Lua state from L2CFighterAIModeBase.
//! - Calls the original Nintendo AI first.
//! - Does nothing during prematch / early match initialization.
//! - Only overrides CPU Luigi.
//! - Uses ordinary AI button/stick input functions; no status or motion forcing.

use core::ffi::c_void;
use std::ffi::CString;

use smash::lib::lua_const::*;

const UPDATE_ACTION_SYMBOL: &str =
    "_ZN7lua2cpp20L2CFighterAIModeBase13update_actionEv";

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct IndirectL2cValue {
    words: [u64; 3],
}

#[repr(C)]
struct LuaState(u64);

#[repr(C)]
struct L2CAgent {
    vtable: *const *const c_void,
    lua_state: *mut LuaState,
}

#[repr(C)]
struct L2CAgentBase {
    agent: L2CAgent,
}

#[repr(C)]
struct L2CFighterAIBase {
    agent_base: L2CAgentBase,
}

#[repr(C)]
struct L2CFighterAIModeBase {
    ai_base: L2CFighterAIBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Vector2f {
    x: f32,
    y: f32,
}

#[repr(transparent)]
#[derive(Clone, Copy)]
struct ControlPadButton(i32);

impl ControlPadButton {
    const JUMP: Self = Self(0x4);
    const CATCH: Self = Self(0x10);
}

mod ffi {
    use super::{ControlPadButton, L2CFighterAIModeBase, LuaState, Vector2f};

    pub mod ai {
        use super::LuaState;

        unsafe extern "C" {
            #[link_name = "_ZN3app2ai12fighter_kindEP9lua_State"]
            pub fn fighter_kind(state: *mut LuaState) -> u32;

            #[link_name = "_ZN3app2ai5pos_xEP9lua_State"]
            pub fn pos_x(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai11status_kindEP9lua_State"]
            pub fn status_kind(state: *mut LuaState) -> i32;

            #[link_name = "_ZN3app2ai12update_countEP9lua_State"]
            pub fn update_count(state: *mut LuaState) -> i32;

            #[link_name = "_ZN3app2ai26disable_command_ground_allEP9lua_State"]
            pub fn disable_command_ground_all(state: *mut LuaState);

            #[link_name = "_ZN3app2ai23disable_command_air_allEP9lua_State"]
            pub fn disable_command_air_all(state: *mut LuaState);

            #[link_name = "_ZN3app2ai33disable_command_attack_button_allEP9lua_State"]
            pub fn disable_command_attack_button_all(state: *mut LuaState);

            #[link_name = "_ZN3app2ai34disable_command_special_button_allEP9lua_State"]
            pub fn disable_command_special_button_all(state: *mut LuaState);
        }
    }

    pub mod ai_system {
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

    pub mod mode_base {
        use super::L2CFighterAIModeBase;

        unsafe extern "C" {
            #[link_name = "_ZN7lua2cpp20L2CFighterAIModeBase23change_mode_action_noneEv"]
            pub fn change_mode_action_none(this: *mut L2CFighterAIModeBase);
        }
    }
}

static mut ORIGINAL_UPDATE_ACTION: *mut c_void = core::ptr::null_mut();

// This probe intentionally tracks one Luigi AI state. That's enough for the
// first stability/control test and avoids heap allocation or locks in the hook.
static mut TRACKED_STATE: usize = 0;
static mut PHASE: u8 = 0;
static mut PHASE_FRAME: u8 = 0;
static mut COOLDOWN_UNTIL: i32 = 0;
static mut FIRST_LUIGI_SEEN_LOGGED: bool = false;

#[inline]
unsafe fn lua_state_from_context(
    context: *mut L2CFighterAIModeBase,
) -> Option<*mut LuaState> {
    if context.is_null() {
        return None;
    }

    let state = (*context).ai_base.agent_base.agent.lua_state;
    if state.is_null() {
        None
    } else {
        Some(state)
    }
}

#[inline]
unsafe fn call_original(
    context: *mut L2CFighterAIModeBase,
) -> IndirectL2cValue {
    if ORIGINAL_UPDATE_ACTION.is_null() {
        return IndirectL2cValue::default();
    }

    let original: unsafe extern "C" fn(
        *mut L2CFighterAIModeBase,
    ) -> IndirectL2cValue = core::mem::transmute(ORIGINAL_UPDATE_ACTION);

    original(context)
}

#[inline]
unsafe fn reset_sequence(frame: i32, cooldown_frames: i32) {
    PHASE = 0;
    PHASE_FRAME = 0;
    COOLDOWN_UNTIL = frame.saturating_add(cooldown_frames);
}

#[inline]
fn neutral_ground_status(status: i32) -> bool {
    status == unsafe { *FIGHTER_STATUS_KIND_WAIT }
        || status == unsafe { *FIGHTER_STATUS_KIND_WALK }
        || status == unsafe { *FIGHTER_STATUS_KIND_DASH }
        || status == unsafe { *FIGHTER_STATUS_KIND_RUN }
        || status == unsafe { *FIGHTER_STATUS_KIND_TURN }
}

#[inline]
fn airborne_status(status: i32) -> bool {
    status == unsafe { *FIGHTER_STATUS_KIND_JUMP }
        || status == unsafe { *FIGHTER_STATUS_KIND_JUMP_AERIAL }
        || status == unsafe { *FIGHTER_STATUS_KIND_FALL }
        || status == unsafe { *FIGHTER_STATUS_KIND_FALL_AERIAL }
        || status == unsafe { *FIGHTER_STATUS_KIND_ATTACK_AIR }
        || status == unsafe { *FIGHTER_STATUS_KIND_ATTACK_AIR_N }
        || status == unsafe { *FIGHTER_STATUS_KIND_ATTACK_AIR_F }
        || status == unsafe { *FIGHTER_STATUS_KIND_ATTACK_AIR_B }
        || status == unsafe { *FIGHTER_STATUS_KIND_ATTACK_AIR_HI }
        || status == unsafe { *FIGHTER_STATUS_KIND_ATTACK_AIR_LW }
}

#[inline]
fn unsafe_probe_status(status: i32) -> bool {
    status == unsafe { *FIGHTER_STATUS_KIND_DEAD }
        || status == unsafe { *FIGHTER_STATUS_KIND_REBIRTH }
        || status == unsafe { *FIGHTER_STATUS_KIND_ENTRY }
        || status == unsafe { *FIGHTER_STATUS_KIND_DAMAGE }
        || status == unsafe { *FIGHTER_STATUS_KIND_DAMAGE_AIR }
        || status == unsafe { *FIGHTER_STATUS_KIND_DAMAGE_FLY }
        || status == unsafe { *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL }
        || status == unsafe { *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR }
}

#[inline]
unsafe fn prepare_override(
    context: *mut L2CFighterAIModeBase,
    state: *mut LuaState,
) {
    ffi::mode_base::change_mode_action_none(context);
    ffi::ai_system::set_action_id_none(state);

    // Stop the stock AI from immediately replacing the explicit probe input.
    ffi::ai::disable_command_ground_all(state);
    ffi::ai::disable_command_air_all(state);
    ffi::ai::disable_command_attack_button_all(state);
    ffi::ai::disable_command_special_button_all(state);

    ffi::ai_system::reset_stick(state);
}

unsafe extern "C" fn update_action_hook(
    context: *mut L2CFighterAIModeBase,
) -> IndirectL2cValue {
    // Preserve Nintendo's normal AI behavior first.
    let original_result = call_original(context);

    let Some(state) = lua_state_from_context(context) else {
        return original_result;
    };

    // update_count is taken from the AI state itself. Prematch/initialization
    // calls are deliberately ignored so this probe does not touch inputs on
    // the VS splash / matchup screen.
    let frame = ffi::ai::update_count(state);
    if frame < 90 {
        return original_result;
    }

    let kind = ffi::ai::fighter_kind(state);
    if kind != *FIGHTER_KIND_LUIGI as u32 {
        return original_result;
    }

    if !FIRST_LUIGI_SEEN_LOGGED {
        FIRST_LUIGI_SEEN_LOGGED = true;
        skyline::println!(
            "[GOD LUIGI] alpha.4: live Luigi AI context confirmed at frame {}",
            frame
        );
    }

    let state_key = state as usize;
    if TRACKED_STATE != state_key {
        TRACKED_STATE = state_key;
        reset_sequence(frame, 90);
    }

    if unsafe_probe_status(ffi::ai::status_kind(state)) {
        reset_sequence(frame, 120);
        return original_result;
    }

    // If the AI input layer is not available, do not write anything.
    if !ffi::ai_system::is_input_available_for_entry(state) {
        reset_sequence(frame, 60);
        return original_result;
    }

    let status = ffi::ai::status_kind(state);

    match PHASE {
        0 => {
            if frame < COOLDOWN_UNTIL {
                return original_result;
            }

            // A deliberately conservative proof-of-life trigger.
            // Only start while Luigi is in a normal grounded state and well
            // away from the rough outer edge.
            let x = ffi::ai::pos_x(state);
            if neutral_ground_status(status) && x.abs() < 35.0 {
                prepare_override(context, state);
                ffi::ai_system::add_button(state, ControlPadButton::JUMP);

                PHASE = 1;
                PHASE_FRAME = 0;

                skyline::println!(
                    "[GOD LUIGI] alpha.4: jump probe started (frame {})",
                    frame
                );
            }
        }

        1 => {
            PHASE_FRAME = PHASE_FRAME.saturating_add(1);
            prepare_override(context, state);

            // Jump was only pressed on the prior AI update: short-hop attempt.
            if airborne_status(status) {
                ffi::ai_system::add_button(state, ControlPadButton::CATCH);
                PHASE = 2;
                PHASE_FRAME = 0;

                skyline::println!(
                    "[GOD LUIGI] alpha.4: aerial grab/Z-Air input (frame {})",
                    frame
                );
            } else if PHASE_FRAME > 12 {
                reset_sequence(frame, 150);
            }
        }

        2 => {
            PHASE_FRAME = PHASE_FRAME.saturating_add(1);
            prepare_override(context, state);

            // A brief second catch submission tolerates one-frame scheduling
            // differences while still behaving like a normal short input.
            if PHASE_FRAME <= 2 {
                ffi::ai_system::add_button(state, ControlPadButton::CATCH);
            }

            if PHASE_FRAME >= 4 {
                let down = Vector2f { x: 0.0, y: -1.0 };
                ffi::ai_system::add_stick_abs(state, &down);

                PHASE = 3;
                PHASE_FRAME = 0;

                skyline::println!(
                    "[GOD LUIGI] alpha.4: fast-fall input started (frame {})",
                    frame
                );
            }
        }

        3 => {
            PHASE_FRAME = PHASE_FRAME.saturating_add(1);
            prepare_override(context, state);

            if airborne_status(status) {
                let down = Vector2f { x: 0.0, y: -1.0 };
                ffi::ai_system::add_stick_abs(state, &down);
            } else {
                skyline::println!(
                    "[GOD LUIGI] alpha.4: probe sequence ended (frame {})",
                    frame
                );
                reset_sequence(frame, 180);
            }

            if PHASE_FRAME > 50 {
                reset_sequence(frame, 180);
            }
        }

        _ => reset_sequence(frame, 120),
    }

    original_result
}

pub fn install() {
    unsafe {
        let symbol = match CString::new(UPDATE_ACTION_SYMBOL) {
            Ok(s) => s,
            Err(_) => {
                skyline::println!("[GOD LUIGI] alpha.4: invalid update_action symbol");
                return;
            }
        };

        let mut target = 0usize;
        skyline::nn::ro::LookupSymbol(
            &mut target,
            symbol.as_ptr() as *const u8,
        );

        if target == 0 {
            skyline::println!(
                "[GOD LUIGI] alpha.4: update_action symbol lookup failed"
            );
            return;
        }

        // If another plugin has already placed a Skyline-style trampoline on
        // this exact function, do not stack a second hook on top of it.
        let first_instruction = core::ptr::read_volatile(target as *const u32);
        if (first_instruction & 0xFFFF_FFE0) == 0x5800_0040 {
            skyline::println!(
                "[GOD LUIGI] alpha.4: update_action is already hooked; refusing to stack"
            );
            return;
        }

        skyline::hooks::A64HookFunction(
            target as *const c_void,
            update_action_hook as *const c_void,
            core::ptr::addr_of_mut!(ORIGINAL_UPDATE_ACTION),
        );

        if ORIGINAL_UPDATE_ACTION.is_null() {
            skyline::println!(
                "[GOD LUIGI] alpha.4: hook install returned no original trampoline"
            );
            return;
        }

        skyline::println!(
            "[GOD LUIGI] alpha.4: direct AI update_action hook installed"
        );
    }
}
