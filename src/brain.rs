use crate::combo::ComboState;
use crate::model::{ConfirmEvent, Decision, FrameSnapshot, Intent, Situation};

#[derive(Clone, Copy, Debug, Default)]
pub struct HabitCounter { pub seen: u16, pub triggered: u16 }
impl HabitCounter {
    pub fn observe(&mut self, event: bool) { self.seen = self.seen.saturating_add(1); if event { self.triggered = self.triggered.saturating_add(1); } }
    pub fn strong(&self) -> bool { self.seen >= 8 && (self.triggered as u32 * 100 / self.seen as u32) >= 55 }
    pub fn decay(&mut self) { self.seen /= 2; self.triggered /= 2; }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Habits {
    pub neutral_jump: HabitCounter,
    pub landing_shield: HabitCounter,
    pub roll_in: HabitCounter,
    pub panic_airdodge: HabitCounter,
    pub neutral_getup: HabitCounter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrainMode { Neutral, Combo, Advantage, Disadvantage, LedgeTrap, PostStockTaunt }

pub struct GodLuigiBrain {
    pub mode: BrainMode,
    pub combo: ComboState,
    pub habits: Habits,
    commit_until: u64,
    last_airdodge: u64,
    last_decay: u64,
    last_opponent_stocks: u8,
    taunt_ready_frame: u64,
}

impl GodLuigiBrain {
    pub fn new(opponent_stocks: u8) -> Self {
        Self {
            mode: BrainMode::Neutral,
            combo: ComboState::default(),
            habits: Habits::default(),
            commit_until: 0,
            last_airdodge: 0,
            last_decay: 0,
            last_opponent_stocks: opponent_stocks,
            taunt_ready_frame: 0,
        }
    }

    fn observe_habits(&mut self, s: &FrameSnapshot) {
        self.habits.neutral_jump.observe(s.habits.neutral_jump);
        self.habits.landing_shield.observe(s.habits.landing_shield);
        self.habits.roll_in.observe(s.habits.roll_in);
        self.habits.panic_airdodge.observe(s.habits.panic_airdodge);
        self.habits.neutral_getup.observe(s.habits.neutral_getup);
        if s.frame.saturating_sub(self.last_decay) >= 300 {
            self.habits.neutral_jump.decay(); self.habits.landing_shield.decay();
            self.habits.roll_in.decay(); self.habits.panic_airdodge.decay();
            self.habits.neutral_getup.decay(); self.last_decay = s.frame;
        }
    }

    pub fn tick(&mut self, s: &FrameSnapshot) -> Decision {
        self.observe_habits(s);

        if s.opponent.stocks < self.last_opponent_stocks {
            self.last_opponent_stocks = s.opponent.stocks;
            self.mode = BrainMode::PostStockTaunt;
            self.taunt_ready_frame = s.frame + 20;
        }

        // A grab confirmation has priority over every normal state.
        if matches!(s.confirm, ConfirmEvent::GrabConnected) {
            self.mode = BrainMode::Combo;
            let d = self.combo.start_from_grab(s);
            self.commit_until = s.frame + d.commit_frames as u64;
            return d;
        }

        if self.combo.active() {
            self.mode = BrainMode::Combo;
            if let Some(d) = self.combo.tick(s) {
                self.commit_until = s.frame + d.commit_frames as u64;
                return d;
            }
            return Decision::new(Intent::VanillaFallback, 1, "combo brain waiting for a real confirm event");
        }

        if self.mode == BrainMode::PostStockTaunt {
            if s.frame >= self.taunt_ready_frame && !s.luigi.in_hitstun && s.luigi.situation == Situation::Ground {
                self.mode = BrainMode::Neutral;
                return Decision::new(Intent::Taunt, 30, "stock taken and Luigi is safe: preserve Taunt-version personality");
            }
            return Decision::new(Intent::TakeCenter, 5, "stock taken: secure stage before taunting");
        }

        // Do not rethink a committed human-style action every single frame.
        if s.frame < self.commit_until {
            return Decision::new(Intent::VanillaFallback, 1, "respect current action commitment window");
        }

        if s.luigi.in_hitstun || matches!(s.luigi.situation, Situation::Offstage) {
            self.mode = BrainMode::Disadvantage;
            return self.disadvantage(s);
        }
        if s.opponent_at_ledge {
            self.mode = BrainMode::LedgeTrap;
            return self.ledge(s);
        }
        if s.opponent.in_hitstun || s.opponent.knocked_down {
            self.mode = BrainMode::Advantage;
            return self.advantage(s);
        }
        self.mode = BrainMode::Neutral;
        self.neutral(s)
    }

    fn commit(&mut self, s: &FrameSnapshot, d: Decision) -> Decision {
        self.commit_until = s.frame + d.commit_frames as u64; d
    }

    fn neutral(&mut self, s: &FrameSnapshot) -> Decision {
        let dist = s.distance();
        let center_delta = s.stage_center_x - s.luigi.x;

        if self.habits.neutral_jump.strong() && dist < 8.0 {
            return self.commit(s, Decision::new(Intent::UpAir, 8, "opponent has shown a repeat neutral-jump habit: call out the jump"));
        }
        if self.habits.landing_shield.strong() && dist < 4.5 {
            return self.commit(s, Decision::new(Intent::Grab, 7, "opponent repeatedly shields on landing: grab the habit"));
        }
        if dist <= 3.5 {
            if s.incoming_threat { return self.commit(s, Decision::new(Intent::Shield, 6, "close threat: defend instead of panic aerial")); }
            return self.commit(s, Decision::new(Intent::Grab, 7, "Raru-style close range: prioritize grab opening"));
        }
        if dist <= 8.5 && s.luigi.situation == Situation::Ground {
            return self.commit(s, Decision::new(Intent::ShortHopZairFastFall, 16, "mid range: deliberate short-hop zair into fast-fall landing"));
        }
        if dist > 11.0 {
            if center_delta.abs() > 8.0 {
                return self.commit(s, Decision::new(Intent::TakeCenter, 10, "long range: reclaim center before overcommitting"));
            }
            return self.commit(s, Decision::new(Intent::Fireball, 16, "long range with center: controlled fireball zoning"));
        }
        self.commit(s, Decision::new(Intent::DownTilt, 7, "grounded mid-close check: low-commitment down tilt"))
    }

    fn advantage(&mut self, s: &FrameSnapshot) -> Decision {
        if s.opponent.knocked_down {
            if self.habits.roll_in.strong() { return self.commit(s, Decision::new(Intent::Grab, 8, "tech chase: opponent has shown roll-in habit")); }
            return self.commit(s, Decision::new(Intent::TechChaseWait, 8, "tech chase: wait for a real option instead of swinging early"));
        }
        if s.opponent.y > s.luigi.y + 6.0 {
            return self.commit(s, Decision::new(Intent::UpAir, 9, "opponent above: maintain juggle with up-air"));
        }
        self.commit(s, Decision::new(Intent::TakeCenter, 8, "advantage ending: keep center and preserve next punish"))
    }

    fn ledge(&mut self, s: &FrameSnapshot) -> Decision {
        if self.habits.neutral_getup.strong() {
            return self.commit(s, Decision::new(Intent::LedgeTrapDownTilt, 10, "repeated neutral getup: cover with down tilt"));
        }
        if s.distance() > 6.0 {
            return self.commit(s, Decision::new(Intent::LedgeTrapFireball, 14, "ledge trap from space: fireball without abandoning stage"));
        }
        self.commit(s, Decision::new(Intent::LedgeTrapDownTilt, 10, "default ledge trap: hold stage and threaten low coverage"))
    }

    fn disadvantage(&mut self, s: &FrameSnapshot) -> Decision {
        if s.luigi.situation == Situation::Offstage {
            return self.commit(s, Decision::new(Intent::Recover, 12, "offstage: prioritize recovery path, never attack just because a PRC rolled it"));
        }
        if s.luigi.situation == Situation::Air {
            if s.incoming_threat && s.frame.saturating_sub(self.last_airdodge) > 60 && s.distance() < 4.5 {
                self.last_airdodge = s.frame;
                return self.commit(s, Decision::new(Intent::AirDodge, 10, "airdodge only under a close, explicit threat with cooldown"));
            }
            if s.luigi.vy <= 0.0 { return self.commit(s, Decision::new(Intent::FastFallToStage, 8, "descending without immediate threat: fast-fall to stage")); }
            return self.commit(s, Decision::new(Intent::DriftToStage, 8, "airborne disadvantage: drift toward safety instead of random airdodge"));
        }
        self.commit(s, Decision::new(Intent::Shield, 6, "grounded disadvantage: stabilize before taking another action"))
    }
}
