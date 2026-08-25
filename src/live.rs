//! GOD LUIGI v2 alpha.5 — HUMAN CORE
//!
//! Runs the real GodLuigiBrain inside L2CFighterAIModeBase::update_action.
//! The adapter reads legal game state from app::ai and emits normal AI
//! stick/button inputs. It does not alter damage, frame data, motion data,
//! hurtboxes, hitboxes, percent, or fighter attributes.

use core::ffi::c_void;
use std::boxed::Box;
use std::ffi::CString;

use smash::lib::lua_const::*;

use crate::brain::GodLuigiBrain;
use crate::model::{
    ConfirmEvent, Decision, FighterSnapshot, FrameSnapshot, HabitEvents, Intent, Move, Situation,
};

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
    const ATTACK: Self = Self(0x1);
    const SPECIAL: Self = Self(0x2);
    const JUMP: Self = Self(0x4);
    const GUARD: Self = Self(0x8);
    const CATCH: Self = Self(0x10);
    const APPEAL_HI: Self = Self(0x400);
}

mod ffi {
    use super::{ControlPadButton, L2CFighterAIModeBase, LuaState, Vector2f};

    pub mod ai {
        use super::LuaState;

        unsafe extern "C" {
            #[link_name = "_ZN3app2ai15is_valid_targetEP9lua_State"]
            pub fn is_valid_target(state: *mut LuaState) -> bool;

            #[link_name = "_ZN3app2ai12fighter_kindEP9lua_State"]
            pub fn fighter_kind(state: *mut LuaState) -> u32;

            #[link_name = "_ZN3app2ai19target_fighter_kindEP9lua_State"]
            pub fn target_fighter_kind(state: *mut LuaState) -> u32;

            #[link_name = "_ZN3app2ai5pos_xEP9lua_State"]
            pub fn pos_x(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai5pos_yEP9lua_State"]
            pub fn pos_y(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai7speed_xEP9lua_State"]
            pub fn speed_x(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai7speed_yEP9lua_State"]
            pub fn speed_y(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai6damageEP9lua_State"]
            pub fn damage(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai2lrEP9lua_State"]
            pub fn lr(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai11status_kindEP9lua_State"]
            pub fn status_kind(state: *mut LuaState) -> i32;

            #[link_name = "_ZN3app2ai12update_countEP9lua_State"]
            pub fn update_count(state: *mut LuaState) -> i32;

            #[link_name = "_ZN3app2ai12target_pos_xEP9lua_State"]
            pub fn target_pos_x(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai12target_pos_yEP9lua_State"]
            pub fn target_pos_y(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai14target_speed_xEP9lua_State"]
            pub fn target_speed_x(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai14target_speed_yEP9lua_State"]
            pub fn target_speed_y(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai13target_damageEP9lua_State"]
            pub fn target_damage(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai18target_status_kindEP9lua_State"]
            pub fn target_status_kind(state: *mut LuaState) -> i32;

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

// We intentionally support one live Luigi CPU context in this alpha.
static mut TRACKED_STATE: usize = 0;
static mut BRAIN_PTR: *mut GodLuigiBrain = core::ptr::null_mut();

static mut ACTIVE_INTENT: Intent = Intent::VanillaFallback;
static mut ACTIVE_START_FRAME: i32 = 0;
static mut ACTIVE_UNTIL_FRAME: i32 = 0;
static mut LAST_ACTION_INTENT: Intent = Intent::VanillaFallback;
static mut LAST_ACTION_FRAME: i32 = -9999;

static mut PENDING_CONFIRM: ConfirmEvent = ConfirmEvent::None;
static mut PENDING_HABITS: HabitEvents = HabitEvents {
    neutral_jump: false,
    landing_shield: false,
    roll_in: false,
    panic_airdodge: false,
    neutral_getup: false,
};

static mut PREV_TARGET_STATUS: i32 = -1;
static mut PREV_TARGET_X: f32 = 0.0;
static mut LAST_TARGET_DAMAGE: f32 = -1.0;
static mut LAST_TARGET_HIT_FRAME: i32 = -9999;
static mut LAST_CONFIRM_FRAME: i32 = -9999;

static mut OPPONENT_STOCKS: u8 = 3;
static mut OPPONENT_WAS_DEAD: bool = false;

static mut RECOVERY_JUMP_USED: bool = false;
static mut RECOVERY_SIDE_B_USED: bool = false;
static mut FIRST_LIVE_LOGGED: bool = false;

#[inline]
unsafe fn lua_state_from_context(
    context: *mut L2CFighterAIModeBase,
) -> Option<*mut LuaState> {
    if context.is_null() {
        return None;
    }
    let state = (*context).ai_base.agent_base.agent.lua_state;
    (!state.is_null()).then_some(state)
}

#[inline]
unsafe fn call_original(context: *mut L2CFighterAIModeBase) -> IndirectL2cValue {
    if ORIGINAL_UPDATE_ACTION.is_null() {
        return IndirectL2cValue::default();
    }
    let original: unsafe extern "C" fn(*mut L2CFighterAIModeBase) -> IndirectL2cValue =
        core::mem::transmute(ORIGINAL_UPDATE_ACTION);
    original(context)
}

#[inline]
fn clamp(v: f32) -> f32 {
    v.clamp(-1.0, 1.0)
}

#[inline]
unsafe fn add_stick(state: *mut LuaState, x: f32, y: f32) {
    let stick = Vector2f {
        x: clamp(x),
        y: clamp(y),
    };
    ffi::ai_system::add_stick_abs(state, &stick);
}

#[inline]
unsafe fn prepare_override(context: *mut L2CFighterAIModeBase, state: *mut LuaState) {
    ffi::mode_base::change_mode_action_none(context);
    ffi::ai_system::set_action_id_none(state);
    ffi::ai::disable_command_ground_all(state);
    ffi::ai::disable_command_air_all(state);
    ffi::ai::disable_command_attack_button_all(state);
    ffi::ai::disable_command_special_button_all(state);
    ffi::ai_system::reset_stick(state);
}

#[inline]
fn is_damage_status(status: i32) -> bool {
    status >= *FIGHTER_STATUS_KIND_DAMAGE && status <= *FIGHTER_STATUS_KIND_DAMAGE_FALL
}

#[inline]
fn is_air_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_JUMP
        || status == *FIGHTER_STATUS_KIND_JUMP_AERIAL
        || status == *FIGHTER_STATUS_KIND_FALL
        || status == *FIGHTER_STATUS_KIND_FALL_AERIAL
        || status == *FIGHTER_STATUS_KIND_FALL_SPECIAL
        || status == *FIGHTER_STATUS_KIND_ATTACK_AIR
        || status == *FIGHTER_STATUS_KIND_ESCAPE_AIR
        || status == *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE
}

#[inline]
fn is_ground_neutral(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_WAIT
        || status == *FIGHTER_STATUS_KIND_WALK
        || status == *FIGHTER_STATUS_KIND_DASH
        || status == *FIGHTER_STATUS_KIND_RUN
        || status == *FIGHTER_STATUS_KIND_TURN
        || status == *FIGHTER_STATUS_KIND_SQUAT
        || status == *FIGHTER_STATUS_KIND_SQUAT_WAIT
}

#[inline]
fn is_shield_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_GUARD_ON
        || status == *FIGHTER_STATUS_KIND_GUARD
        || status == *FIGHTER_STATUS_KIND_GUARD_DAMAGE
}

#[inline]
fn is_knockdown_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_DOWN
        || status == *FIGHTER_STATUS_KIND_DOWN_WAIT
        || status == *FIGHTER_STATUS_KIND_DOWN_WAIT_CONTINUE
        || status == *FIGHTER_STATUS_KIND_PASSIVE
        || status == *FIGHTER_STATUS_KIND_PASSIVE_FB
}

#[inline]
fn is_ledge_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_CLIFF_CATCH
        || status == *FIGHTER_STATUS_KIND_CLIFF_WAIT
}

#[inline]
fn is_offensive_status(status: i32) -> bool {
    status == *FIGHTER_STATUS_KIND_ATTACK
        || status == *FIGHTER_STATUS_KIND_ATTACK_DASH
        || status == *FIGHTER_STATUS_KIND_ATTACK_S3
        || status == *FIGHTER_STATUS_KIND_ATTACK_HI3
        || status == *FIGHTER_STATUS_KIND_ATTACK_LW3
        || status == *FIGHTER_STATUS_KIND_ATTACK_S4_START
        || status == *FIGHTER_STATUS_KIND_ATTACK_S4
        || status == *FIGHTER_STATUS_KIND_ATTACK_HI4_START
        || status == *FIGHTER_STATUS_KIND_ATTACK_HI4
        || status == *FIGHTER_STATUS_KIND_ATTACK_LW4_START
        || status == *FIGHTER_STATUS_KIND_ATTACK_LW4
        || status == *FIGHTER_STATUS_KIND_ATTACK_AIR
        || status == *FIGHTER_STATUS_KIND_CATCH
        || status == *FIGHTER_STATUS_KIND_SPECIAL_N
        || status == *FIGHTER_STATUS_KIND_SPECIAL_S
        || status == *FIGHTER_STATUS_KIND_SPECIAL_HI
        || status == *FIGHTER_STATUS_KIND_SPECIAL_LW
}

#[inline]
fn offstage_from_coords(x: f32, y: f32) -> bool {
    y < -7.0 || (x.abs() > 55.0 && y < 14.0)
}

#[inline]
fn situation_from(status: i32, x: f32, y: f32) -> Situation {
    if is_ledge_status(status) {
        Situation::Ledge
    } else if offstage_from_coords(x, y) {
        Situation::Offstage
    } else if is_air_status(status) || is_damage_status(status) {
        Situation::Air
    } else {
        Situation::Ground
    }
}

unsafe fn reset_runtime(state: *mut LuaState) {
    TRACKED_STATE = state as usize;

    if !BRAIN_PTR.is_null() {
        drop(Box::from_raw(BRAIN_PTR));
    }
    BRAIN_PTR = Box::into_raw(Box::new(GodLuigiBrain::new(3)));

    ACTIVE_INTENT = Intent::VanillaFallback;
    ACTIVE_START_FRAME = 0;
    ACTIVE_UNTIL_FRAME = 0;
    LAST_ACTION_INTENT = Intent::VanillaFallback;
    LAST_ACTION_FRAME = -9999;

    PENDING_CONFIRM = ConfirmEvent::None;
    PENDING_HABITS = HabitEvents::default();

    PREV_TARGET_STATUS = -1;
    PREV_TARGET_X = 0.0;
    LAST_TARGET_DAMAGE = ffi::ai::target_damage(state);
    LAST_TARGET_HIT_FRAME = -9999;
    LAST_CONFIRM_FRAME = -9999;

    OPPONENT_STOCKS = 3;
    OPPONENT_WAS_DEAD = false;
    RECOVERY_JUMP_USED = false;
    RECOVERY_SIDE_B_USED = false;
}

#[inline]
fn move_from_intent(intent: Intent) -> Option<Move> {
    match intent {
        Intent::ShortHopDair => Some(Move::Dair),
        Intent::FastFallNair => Some(Move::Nair),
        Intent::FallingUpAir | Intent::UpAir => Some(Move::Uair),
        Intent::FallingZair | Intent::ShortHopZairFastFall => Some(Move::Zair),
        Intent::DashUpB => Some(Move::UpB),
        Intent::ComboBackAir | Intent::BackAir => Some(Move::Bair),
        Intent::ComboCyclone => Some(Move::Cyclone),
        Intent::DownTilt | Intent::LedgeTrapDownTilt => Some(Move::Dtilt),
        _ => None,
    }
}

unsafe fn observe_confirm_and_habits(
    state: *mut LuaState,
    frame: i32,
    luigi_x: f32,
    target_x: f32,
    target_status: i32,
    target_damage: f32,
) {
    let damage_delta = if LAST_TARGET_DAMAGE >= 0.0 {
        target_damage - LAST_TARGET_DAMAGE
    } else {
        0.0
    };

    if is_damage_status(target_status) {
        LAST_TARGET_HIT_FRAME = frame;
    }

    let action_for_confirm = if ACTIVE_INTENT != Intent::VanillaFallback {
        ACTIVE_INTENT
    } else if frame.saturating_sub(LAST_ACTION_FRAME) <= 12 {
        LAST_ACTION_INTENT
    } else {
        Intent::VanillaFallback
    };

    let target_captured = target_status == *FIGHTER_STATUS_KIND_CAPTURE_PULLED
        || target_status == *FIGHTER_STATUS_KIND_CAPTURE_WAIT
        || target_status == *FIGHTER_STATUS_KIND_CAPTURE_DAMAGE;

    if frame != LAST_CONFIRM_FRAME {
        if action_for_confirm == Intent::Grab && target_captured {
            PENDING_CONFIRM = ConfirmEvent::GrabConnected;
            LAST_CONFIRM_FRAME = frame;
        } else if damage_delta > 0.15 {
            PENDING_CONFIRM = match action_for_confirm {
                Intent::ThrowDown => ConfirmEvent::DownThrowConnected,
                Intent::ThrowUp => ConfirmEvent::UpThrowConnected,
                _ => move_from_intent(action_for_confirm)
                    .map(ConfirmEvent::HitConnected)
                    .unwrap_or(ConfirmEvent::None),
            };
            if PENDING_CONFIRM != ConfirmEvent::None {
                LAST_CONFIRM_FRAME = frame;
            }
        }
    }

    // Opponent habit observations are event-based and accumulated until the
    // brain's next decision tick.
    if PREV_TARGET_STATUS >= 0 {
        let prev_ground_neutral = is_ground_neutral(PREV_TARGET_STATUS);
        let now_jump = target_status == *FIGHTER_STATUS_KIND_JUMP_SQUAT
            || target_status == *FIGHTER_STATUS_KIND_JUMP
            || target_status == *FIGHTER_STATUS_KIND_JUMP_AERIAL;
        if prev_ground_neutral && now_jump {
            PENDING_HABITS.neutral_jump = true;
        }

        if is_air_status(PREV_TARGET_STATUS) && is_shield_status(target_status) {
            PENDING_HABITS.landing_shield = true;
        }

        if target_status == *FIGHTER_STATUS_KIND_ESCAPE_F
            || target_status == *FIGHTER_STATUS_KIND_ESCAPE_B
        {
            let old_dist = (PREV_TARGET_X - luigi_x).abs();
            let new_dist = (target_x - luigi_x).abs();
            if new_dist + 0.4 < old_dist {
                PENDING_HABITS.roll_in = true;
            }
        }

        if (target_status == *FIGHTER_STATUS_KIND_ESCAPE_AIR
            || target_status == *FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE)
            && frame.saturating_sub(LAST_TARGET_HIT_FRAME) <= 45
        {
            PENDING_HABITS.panic_airdodge = true;
        }

        if target_status == *FIGHTER_STATUS_KIND_CLIFF_CLIMB {
            PENDING_HABITS.neutral_getup = true;
        }
    }

    let target_dead = target_status == *FIGHTER_STATUS_KIND_DEAD;
    if target_dead && !OPPONENT_WAS_DEAD {
        OPPONENT_STOCKS = OPPONENT_STOCKS.saturating_sub(1);
        PENDING_CONFIRM = ConfirmEvent::OpponentStockLost;
    }
    OPPONENT_WAS_DEAD = target_dead;

    PREV_TARGET_STATUS = target_status;
    PREV_TARGET_X = target_x;
    LAST_TARGET_DAMAGE = target_damage;
}

unsafe fn build_snapshot(state: *mut LuaState, frame: i32) -> FrameSnapshot {
    let lx = ffi::ai::pos_x(state);
    let ly = ffi::ai::pos_y(state);
    let lvx = ffi::ai::speed_x(state);
    let lvy = ffi::ai::speed_y(state);
    let lp = ffi::ai::damage(state);
    let ls = ffi::ai::status_kind(state);

    let ox = ffi::ai::target_pos_x(state);
    let oy = ffi::ai::target_pos_y(state);
    let ovx = ffi::ai::target_speed_x(state);
    let ovy = ffi::ai::target_speed_y(state);
    let op = ffi::ai::target_damage(state);
    let os = ffi::ai::target_status_kind(state);

    observe_confirm_and_habits(state, frame, lx, ox, os, op);

    let dx = ox - lx;
    let dy = oy - ly;
    let dist = (dx * dx + dy * dy).sqrt();

    let approaching = if dx.abs() > 0.1 {
        ovx.signum() == (-dx).signum()
    } else {
        false
    };

    let incoming_threat =
        (dist < 5.4 && is_offensive_status(os)) || (dist < 3.8 && approaching);

    let confirm = PENDING_CONFIRM;
    PENDING_CONFIRM = ConfirmEvent::None;

    let habits = PENDING_HABITS;
    PENDING_HABITS = HabitEvents::default();

    FrameSnapshot {
        frame: frame.max(0) as u64,
        luigi: FighterSnapshot {
            percent: lp,
            x: lx,
            y: ly,
            vx: lvx,
            vy: lvy,
            situation: situation_from(ls, lx, ly),
            in_hitstun: is_damage_status(ls),
            in_shield: is_shield_status(ls),
            knocked_down: is_knockdown_status(ls),
            stocks: 3,
        },
        opponent: FighterSnapshot {
            percent: op,
            x: ox,
            y: oy,
            vx: ovx,
            vy: ovy,
            situation: situation_from(os, ox, oy),
            in_hitstun: is_damage_status(os),
            in_shield: is_shield_status(os),
            knocked_down: is_knockdown_status(os),
            stocks: OPPONENT_STOCKS,
        },
        confirm,
        habits,
        incoming_threat,
        opponent_at_ledge: is_ledge_status(os),
        stage_center_x: 0.0,
    }
}

unsafe fn defensive_survival_input(state: *mut LuaState, frame: i32) {
    if !ffi::ai_system::is_input_available_for_entry(state) {
        return;
    }

    let x = ffi::ai::pos_x(state);
    let y = ffi::ai::pos_y(state);
    let vx = ffi::ai::speed_x(state);
    let vy = ffi::ai::speed_y(state);

    // Survival-biased human DI/LSI heuristic:
    // - bias horizontally toward stage center;
    // - use downward LSI on strongly upward launch;
    // - use up/in on mostly horizontal launch unless already high.
    let inward = if x >= 0.0 { -1.0 } else { 1.0 };
    let mut sx = inward;
    let mut sy;

    if vy.abs() > vx.abs() * 1.20 {
        sy = if vy > 0.0 { -0.78 } else { 0.35 };
    } else {
        sy = if y > 24.0 { -0.55 } else { 0.68 };
    }

    // Best-effort SDI pulse. True SDI is sampled in hitstop through a separate
    // engine path; alternating the legal stick input here lets us test whether
    // this AI update cadence is sampled during multihit hitstop.
    if vx.abs() + vy.abs() < 0.20 {
        match (frame / 2).rem_euclid(3) {
            0 => {
                sx = inward;
                sy = 0.75;
            }
            1 => {
                sx = inward * 0.15;
                sy = -0.90;
            }
            _ => {
                sx = inward;
                sy = 0.10;
            }
        }
    }

    ffi::ai_system::reset_stick(state);
    add_stick(state, sx, sy);
}

unsafe fn recovery_control(
    context: *mut L2CFighterAIModeBase,
    state: *mut LuaState,
    snapshot: &FrameSnapshot,
) {
    if !ffi::ai_system::is_input_available_for_entry(state) {
        return;
    }

    prepare_override(context, state);

    let x = snapshot.luigi.x;
    let y = snapshot.luigi.y;
    let vy = snapshot.luigi.vy;
    let inward = if x >= 0.0 { -1.0 } else { 1.0 };

    // Land/reset recovery resource bookkeeping once we're safely back.
    if snapshot.luigi.situation == Situation::Ground {
        RECOVERY_JUMP_USED = false;
        RECOVERY_SIDE_B_USED = false;
        return;
    }

    // Very low: stop being cute and Up-B.
    if y < -23.0 {
        add_stick(state, inward * 0.35, 1.0);
        ffi::ai_system::add_button(state, ControlPadButton::SPECIAL);
        return;
    }

    // Far horizontally and not too low: Green Missile once, inward.
    if x.abs() > 62.0 && y > -20.0 && !RECOVERY_SIDE_B_USED {
        add_stick(state, inward, 0.05);
        ffi::ai_system::add_button(state, ControlPadButton::SPECIAL);
        RECOVERY_SIDE_B_USED = true;
        return;
    }

    // Use one jump as a recovery resource rather than panic airdodging.
    if y < 4.0 && vy < -0.35 && !RECOVERY_JUMP_USED {
        add_stick(state, inward, 0.55);
        ffi::ai_system::add_button(state, ControlPadButton::JUMP);
        RECOVERY_JUMP_USED = true;
        return;
    }

    // Low-ish and falling after the jump/side-B options: Up-B.
    if y < -10.0 && vy < 0.0 {
        add_stick(state, inward * 0.45, 1.0);
        ffi::ai_system::add_button(state, ControlPadButton::SPECIAL);
        return;
    }

    // Otherwise preserve resources and drift toward stage.
    add_stick(state, inward, if y > 8.0 { -0.15 } else { 0.25 });
}

fn matchup_adjust(target_kind: u32, s: &FrameSnapshot, d: Decision) -> Decision {
    let dist = s.distance();

    // Kazuya / "demon": do not volunteer for point-blank scramble situations.
    if target_kind == *FIGHTER_KIND_DEMON as u32 {
        if dist < 4.5 && s.incoming_threat {
            return Decision::new(
                Intent::Shield,
                6,
                "matchup: Kazuya close threat - defend instead of feeding a scramble",
            );
        }
        if (4.5..=9.5).contains(&dist)
            && d.intent == Intent::ShortHopZairFastFall
        {
            return Decision::new(
                Intent::Fireball,
                12,
                "matchup: Kazuya midrange - force approach before committing aerial movement",
            );
        }
    }

    // Sonic: hold valuable stage instead of chasing his movement around.
    if target_kind == *FIGHTER_KIND_SONIC as u32 && dist > 9.0 {
        if s.luigi.x.abs() > 8.0 {
            return Decision::new(
                Intent::TakeCenter,
                10,
                "matchup: Sonic - refuse the chase and own center",
            );
        }
        return Decision::new(
            Intent::Fireball,
            14,
            "matchup: Sonic - center secured, make him interact",
        );
    }

    // Steve / Pickel: don't stand at full screen while he gets unlimited setup.
    if target_kind == *FIGHTER_KIND_PICKEL as u32 && dist > 10.0 {
        if s.luigi.x.abs() > 7.0 {
            return Decision::new(
                Intent::TakeCenter,
                10,
                "matchup: Steve - advance through center without reckless jump-ins",
            );
        }
        return Decision::new(
            Intent::Fireball,
            12,
            "matchup: Steve - controlled projectile pressure on setup space",
        );
    }

    d
}

fn strategic_adjust(target_kind: u32, s: &FrameSnapshot, d: Decision) -> Decision {
    // Safe edgeguarding: only leave stage for an opponent who is high enough
    // to contest without turning Luigi's advantage into his own death.
    if s.opponent.situation == Situation::Offstage
        && s.luigi.situation == Situation::Ground
    {
        let dist = s.distance();

        if s.opponent.y < -14.0 || dist > 17.0 {
            return Decision::new(
                Intent::LedgeTrapFireball,
                12,
                "edgeguard: opponent low/far - projectile coverage while retaining stage",
            );
        }

        if s.luigi.x.abs() > 28.0
            && s.opponent.y > -9.0
            && s.opponent.y < 13.0
            && dist < 13.0
        {
            return Decision::new(
                Intent::BackAir,
                10,
                "edgeguard: high nearby recovery - controlled short-hop back-air attempt",
            );
        }

        return Decision::new(
            Intent::LedgeTrapDownTilt,
            10,
            "edgeguard: stay onstage and cover the ledge instead of overextending",
        );
    }

    // Stage-control veto: do not abandon a bad corner for a low-value poke.
    if s.luigi.situation == Situation::Ground
        && s.luigi.x.abs() > 30.0
        && s.distance() > 7.0
        && (d.intent == Intent::DownTilt
            || d.intent == Intent::ShortHopZairFastFall)
    {
        return Decision::new(
            Intent::TakeCenter,
            10,
            "stage control: leave the corner before taking a low-value interaction",
        );
    }

    matchup_adjust(target_kind, s, d)
}

unsafe fn execute_intent(
    context: *mut L2CFighterAIModeBase,
    state: *mut LuaState,
    s: &FrameSnapshot,
    intent: Intent,
    age: i32,
) {
    if !ffi::ai_system::is_input_available_for_entry(state) {
        return;
    }

    if intent == Intent::Recover {
        recovery_control(context, state, s);
        return;
    }

    prepare_override(context, state);

    let dx = s.opponent.x - s.luigi.x;
    let toward = if dx >= 0.0 { 1.0 } else { -1.0 };
    let inward = if s.luigi.x >= 0.0 { -1.0 } else { 1.0 };
    let lr = ffi::ai::lr(state);
    let back = if lr >= 0.0 { -1.0 } else { 1.0 };

    match intent {
        Intent::VanillaFallback => {
            // Alpha.5 intentionally avoids handing airborne decision-making
            // straight back to the stock CPU, which is where random airdodge
            // habits re-entered in alpha.4.
            if s.luigi.situation == Situation::Air {
                add_stick(state, inward, if s.luigi.vy <= 0.0 { -0.75 } else { 0.05 });
            } else {
                add_stick(state, inward * 0.65, 0.0);
            }
        }

        Intent::TakeCenter => add_stick(state, inward, 0.0),

        Intent::Fireball | Intent::LedgeTrapFireball => {
            if age <= 1 {
                ffi::ai_system::add_button(state, ControlPadButton::SPECIAL);
            }
        }

        Intent::Grab => {
            if s.distance() > 2.4 {
                add_stick(state, toward * 0.85, 0.0);
            }
            if age <= 2 {
                ffi::ai_system::add_button(state, ControlPadButton::CATCH);
            }
        }

        Intent::DownTilt | Intent::LedgeTrapDownTilt => {
            add_stick(state, 0.0, -0.95);
            if age <= 1 {
                ffi::ai_system::add_button(state, ControlPadButton::ATTACK);
            }
        }

        Intent::UpAir => {
            if s.luigi.situation == Situation::Ground && age == 0 {
                ffi::ai_system::add_button(state, ControlPadButton::JUMP);
            } else if age >= 2 && age <= 4 {
                add_stick(state, toward * 0.15, 0.90);
                ffi::ai_system::add_button(state, ControlPadButton::ATTACK);
            }
        }

        Intent::BackAir => {
            if s.luigi.situation == Situation::Ground && age == 0 {
                add_stick(state, toward * 0.55, 0.0);
                ffi::ai_system::add_button(state, ControlPadButton::JUMP);
            } else if age >= 2 && age <= 4 {
                add_stick(state, back, 0.05);
                ffi::ai_system::add_button(state, ControlPadButton::ATTACK);
            } else if age >= 5 {
                add_stick(state, inward * 0.55, -0.70);
            }
        }

        Intent::ShortHopZairFastFall => {
            if age == 0 {
                add_stick(state, toward * 0.35, 0.0);
                ffi::ai_system::add_button(state, ControlPadButton::JUMP);
            } else if age == 2 || age == 3 {
                add_stick(state, toward * 0.45, 0.0);
                ffi::ai_system::add_button(state, ControlPadButton::CATCH);
            } else if age >= 5 {
                add_stick(state, toward * 0.30, -0.95);
            }
        }

        Intent::Shield => {
            if age <= 5 {
                ffi::ai_system::add_button(state, ControlPadButton::GUARD);
            }
        }

        Intent::DriftToStage => add_stick(state, inward, 0.05),

        Intent::FastFallToStage => add_stick(state, inward * 0.75, -1.0),

        Intent::AirDodge => {
            // The brain already imposes a long cooldown and requires a real
            // close threat. No random neutral airdodge spam.
            if age <= 1 {
                add_stick(state, inward * 0.70, -0.30);
                ffi::ai_system::add_button(state, ControlPadButton::GUARD);
            }
        }

        Intent::TechChaseWait => {
            if s.distance() > 2.8 {
                add_stick(state, toward * 0.70, 0.0);
            }
        }

        Intent::Taunt => {
            if age == 0 {
                ffi::ai_system::add_button(state, ControlPadButton::APPEAL_HI);
            }
        }

        Intent::ThrowDown => {
            add_stick(state, 0.0, -1.0);
            if age <= 2 {
                ffi::ai_system::add_button(state, ControlPadButton::ATTACK);
            }
        }

        Intent::ThrowUp => {
            add_stick(state, 0.0, 1.0);
            if age <= 2 {
                ffi::ai_system::add_button(state, ControlPadButton::ATTACK);
            }
        }

        Intent::ShortHopDair => {
            if age == 0 {
                add_stick(state, toward * 0.25, 0.0);
                ffi::ai_system::add_button(state, ControlPadButton::JUMP);
            } else if age >= 2 && age <= 4 {
                add_stick(state, toward * 0.15, -1.0);
                ffi::ai_system::add_button(state, ControlPadButton::ATTACK);
            } else if age >= 5 {
                add_stick(state, toward * 0.15, -1.0);
            }
        }

        Intent::FastFallNair => {
            if age <= 1 {
                ffi::ai_system::add_button(state, ControlPadButton::ATTACK);
            } else if age >= 3 {
                add_stick(state, toward * 0.10, -1.0);
            }
        }

        Intent::FallingUpAir => {
            if age <= 2 {
                add_stick(state, toward * 0.10, 0.92);
                ffi::ai_system::add_button(state, ControlPadButton::ATTACK);
            } else if age >= 4 {
                add_stick(state, toward * 0.10, -0.95);
            }
        }

        Intent::FallingZair => {
            if age <= 1 {
                ffi::ai_system::add_button(state, ControlPadButton::CATCH);
            } else if age >= 3 {
                add_stick(state, toward * 0.15, -1.0);
            }
        }

        Intent::DashUpB => {
            if age <= 2 {
                add_stick(state, toward, 0.0);
            } else if age == 3 || age == 4 {
                add_stick(state, toward * 0.15, 1.0);
                ffi::ai_system::add_button(state, ControlPadButton::SPECIAL);
            }
        }

        Intent::ComboBackAir => {
            if age == 0 {
                ffi::ai_system::add_button(state, ControlPadButton::JUMP);
            } else if age >= 2 && age <= 4 {
                add_stick(state, back, 0.0);
                ffi::ai_system::add_button(state, ControlPadButton::ATTACK);
            }
        }

        Intent::ComboCyclone => {
            if age <= 2 {
                add_stick(state, toward * 0.10, -1.0);
                ffi::ai_system::add_button(state, ControlPadButton::SPECIAL);
            }
        }

        Intent::Recover => unreachable!(),
    }
}

unsafe fn choose_and_start_action(
    state: *mut LuaState,
    frame: i32,
    snapshot: &FrameSnapshot,
) {
    if BRAIN_PTR.is_null() {
        BRAIN_PTR = Box::into_raw(Box::new(GodLuigiBrain::new(OPPONENT_STOCKS)));
    }

    let target_kind = ffi::ai::target_fighter_kind(state);
    let brain = &mut *BRAIN_PTR;
    let raw = brain.tick(snapshot);
    let mut decision = strategic_adjust(target_kind, snapshot, raw);

    // Never give airborne neutral/disadvantage straight back to the stock CPU.
    // This closes the door on the random airdodge behavior we observed.
    if decision.intent == Intent::VanillaFallback {
        decision = if snapshot.luigi.situation == Situation::Air {
            if snapshot.luigi.vy <= 0.0 {
                Decision::new(
                    Intent::FastFallToStage,
                    6,
                    "runtime fallback: controlled landing instead of stock CPU aerial panic",
                )
            } else {
                Decision::new(
                    Intent::DriftToStage,
                    6,
                    "runtime fallback: controlled drift instead of stock CPU aerial panic",
                )
            }
        } else {
            Decision::new(
                Intent::TakeCenter,
                5,
                "runtime fallback: preserve stage rather than roll a random stock-AI action",
            )
        };
    }

    ACTIVE_INTENT = decision.intent;
    ACTIVE_START_FRAME = frame;
    ACTIVE_UNTIL_FRAME = frame.saturating_add(decision.commit_frames.max(1) as i32);
    LAST_ACTION_INTENT = decision.intent;
    LAST_ACTION_FRAME = frame;
}

unsafe extern "C" fn update_action_hook(
    context: *mut L2CFighterAIModeBase,
) -> IndirectL2cValue {
    // Nintendo's original AI still runs first so game state advances normally.
    // Our legal input decisions are applied afterwards.
    let original_result = call_original(context);

    let Some(state) = lua_state_from_context(context) else {
        return original_result;
    };

    let frame = ffi::ai::update_count(state);

    // Leave matchup/loading initialization completely untouched.
    if frame < 90 {
        return original_result;
    }

    if ffi::ai::fighter_kind(state) != *FIGHTER_KIND_LUIGI as u32 {
        return original_result;
    }

    if !ffi::ai::is_valid_target(state) {
        return original_result;
    }

    if !FIRST_LIVE_LOGGED {
        FIRST_LIVE_LOGGED = true;
        skyline::println!(
            "[GOD LUIGI] alpha.5: Luigi L2CFighterAIModeBase context active"
        );
    }

    if TRACKED_STATE != state as usize || BRAIN_PTR.is_null() {
        reset_runtime(state);
        skyline::println!("[GOD LUIGI] alpha.5: HUMAN CORE runtime reset");
    }

    let status = ffi::ai::status_kind(state);

    // DI / LSI and best-effort SDI are higher priority than attacking.
    if is_damage_status(status) {
        ACTIVE_INTENT = Intent::VanillaFallback;
        ACTIVE_UNTIL_FRAME = frame;
        defensive_survival_input(state, frame);
        return original_result;
    }

    let snapshot = build_snapshot(state, frame);

    // Recovery is its own high-priority system and deliberately avoids
    // stock-CPU panic airdodges.
    if snapshot.luigi.situation == Situation::Offstage {
        ACTIVE_INTENT = Intent::Recover;
        ACTIVE_START_FRAME = frame;
        ACTIVE_UNTIL_FRAME = frame.saturating_add(4);
        recovery_control(context, state, &snapshot);
        return original_result;
    } else if snapshot.luigi.situation == Situation::Ground {
        RECOVERY_JUMP_USED = false;
        RECOVERY_SIDE_B_USED = false;
    }

    if frame >= ACTIVE_UNTIL_FRAME || ACTIVE_INTENT == Intent::VanillaFallback {
        choose_and_start_action(state, frame, &snapshot);
    }

    let age = frame.saturating_sub(ACTIVE_START_FRAME);
    execute_intent(context, state, &snapshot, ACTIVE_INTENT, age);

    original_result
}

pub fn install() {
    unsafe {
        let symbol = match CString::new(UPDATE_ACTION_SYMBOL) {
            Ok(s) => s,
            Err(_) => {
                skyline::println!("[GOD LUIGI] alpha.5: invalid update_action symbol");
                return;
            }
        };

        let mut target = 0usize;
        skyline::nn::ro::LookupSymbol(&mut target, symbol.as_ptr() as *const u8);

        if target == 0 {
            skyline::println!(
                "[GOD LUIGI] alpha.5: update_action symbol lookup failed"
            );
            return;
        }

        // Refuse to stack directly on another Skyline-style hook. During
        // alpha.5 testing the original Better AI plugin must remain disabled.
        let first_instruction = core::ptr::read_volatile(target as *const u32);
        if (first_instruction & 0xFFFF_FFE0) == 0x5800_0040 {
            skyline::println!(
                "[GOD LUIGI] alpha.5: update_action already hooked; refusing to stack"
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
                "[GOD LUIGI] alpha.5: hook install returned no original trampoline"
            );
            return;
        }

        skyline::println!(
            "[GOD LUIGI] alpha.5 HUMAN CORE: direct AI hook installed"
        );
    }
}
