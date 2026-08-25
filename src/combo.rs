use crate::model::{ConfirmEvent, Decision, FrameSnapshot, Intent, Move};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboRoute {
    None,
    ZeroToDeath,
    LowDamage,
    MidConfirm,
    HighKill,
    UpThrow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboStep {
    Idle,
    NeedDownThrow,
    NeedUpThrow,
    FirstDair,
    FastFallNair,
    SecondDair,
    FallingLink,
    FinishUpB,
    MidUpAir,
    HighFinisher,
    UpThrowFollowup,
}

#[derive(Clone, Copy, Debug)]
pub struct ComboState {
    pub route: ComboRoute,
    pub step: ComboStep,
    pub deadline: u64,
    pub expected: Option<Move>,
}

impl Default for ComboState {
    fn default() -> Self {
        Self { route: ComboRoute::None, step: ComboStep::Idle, deadline: 0, expected: None }
    }
}

impl ComboState {
    pub fn active(&self) -> bool { self.route != ComboRoute::None }
    pub fn clear(&mut self) { *self = Self::default(); }

    pub fn start_from_grab(&mut self, s: &FrameSnapshot) -> Decision {
        // Candidate windows are intentionally broad. They are NOT claims that a
        // route is universally true at every value; live confirmations gate every step.
        let p = s.opponent.percent;
        let near_edge = s.near_edge();
        if p <= 22.0 {
            self.route = ComboRoute::ZeroToDeath;
            self.step = ComboStep::NeedDownThrow;
            self.deadline = s.frame + 24;
            Decision::new(Intent::ThrowDown, 4, "low-percent grab: begin real Luigi down-throw conversion")
        } else if p <= 60.0 {
            self.route = ComboRoute::LowDamage;
            self.step = ComboStep::NeedDownThrow;
            self.deadline = s.frame + 24;
            Decision::new(Intent::ThrowDown, 4, "damage route: down throw into confirmed aerial follow-up")
        } else if p <= 100.0 {
            self.route = ComboRoute::MidConfirm;
            self.step = ComboStep::NeedDownThrow;
            self.deadline = s.frame + 24;
            Decision::new(Intent::ThrowDown, 4, "mid-percent grab: hunt a real down-throw confirm")
        } else if near_edge {
            self.route = ComboRoute::HighKill;
            self.step = ComboStep::NeedDownThrow;
            self.deadline = s.frame + 24;
            Decision::new(Intent::ThrowDown, 4, "high-percent edge grab: down throw into positional kill-confirm check")
        } else {
            self.route = ComboRoute::UpThrow;
            self.step = ComboStep::NeedUpThrow;
            self.deadline = s.frame + 24;
            Decision::new(Intent::ThrowUp, 4, "high center-stage grab: use safer up-throw follow-up candidate")
        }
    }

    pub fn tick(&mut self, s: &FrameSnapshot) -> Option<Decision> {
        if !self.active() { return None; }
        if matches!(s.confirm, ConfirmEvent::ComboBroken) || s.frame > self.deadline {
            self.clear();
            return Some(Decision::new(Intent::VanillaFallback, 2, "combo stopped being real: abort immediately"));
        }

        match (self.route, self.step, s.confirm) {
            (ComboRoute::ZeroToDeath, ComboStep::NeedDownThrow, ConfirmEvent::DownThrowConnected) => {
                self.step = ComboStep::FirstDair; self.expected = Some(Move::Dair); self.deadline = s.frame + 20;
                Some(Decision::new(Intent::ShortHopDair, 7, "confirmed down throw: short-hop dair starter"))
            }
            (ComboRoute::ZeroToDeath, ComboStep::FirstDair, ConfirmEvent::HitConnected(Move::Dair)) => {
                self.step = ComboStep::FastFallNair; self.expected = Some(Move::Nair); self.deadline = s.frame + 18;
                Some(Decision::new(Intent::FastFallNair, 7, "dair connected: fast-fall nair link"))
            }
            (ComboRoute::ZeroToDeath, ComboStep::FastFallNair, ConfirmEvent::HitConnected(Move::Nair)) => {
                self.step = ComboStep::SecondDair; self.expected = Some(Move::Dair); self.deadline = s.frame + 18;
                Some(Decision::new(Intent::ShortHopDair, 7, "nair connected: second short-hop dair"))
            }
            (ComboRoute::ZeroToDeath, ComboStep::SecondDair, ConfirmEvent::HitConnected(Move::Dair)) => {
                self.step = ComboStep::FallingLink; self.deadline = s.frame + 18;
                if s.dx().abs() > 3.4 {
                    self.expected = Some(Move::Zair);
                    Some(Decision::new(Intent::FallingZair, 7, "second dair connected with separation: use falling zair link"))
                } else {
                    self.expected = Some(Move::Uair);
                    Some(Decision::new(Intent::FallingUpAir, 7, "second dair connected: use falling up-air link"))
                }
            }
            (ComboRoute::ZeroToDeath, ComboStep::FallingLink, ConfirmEvent::HitConnected(Move::Uair))
            | (ComboRoute::ZeroToDeath, ComboStep::FallingLink, ConfirmEvent::HitConnected(Move::Zair)) => {
                self.step = ComboStep::FinishUpB; self.expected = Some(Move::UpB); self.deadline = s.frame + 20;
                Some(Decision::new(Intent::DashUpB, 10, "final link connected: chase grounded sweetspot Up-B confirm"))
            }
            (ComboRoute::ZeroToDeath, ComboStep::FinishUpB, ConfirmEvent::HitConnected(Move::UpB)) => {
                self.clear();
                Some(Decision::new(Intent::VanillaFallback, 4, "combo completed: return to advantage/neutral brain"))
            }

            // Low-percent damage route: do not force the whole zero-to-death if the window is gone.
            (ComboRoute::LowDamage, ComboStep::NeedDownThrow, ConfirmEvent::DownThrowConnected) => {
                self.step = ComboStep::FirstDair; self.expected = Some(Move::Dair); self.deadline = s.frame + 18;
                Some(Decision::new(Intent::ShortHopDair, 7, "down throw confirmed: start conservative dair extension"))
            }
            (ComboRoute::LowDamage, ComboStep::FirstDair, ConfirmEvent::HitConnected(Move::Dair)) => {
                self.step = ComboStep::MidUpAir; self.expected = Some(Move::Uair); self.deadline = s.frame + 18;
                Some(Decision::new(Intent::FallingUpAir, 7, "dair connected: convert to up-air and preserve advantage"))
            }
            (ComboRoute::LowDamage, ComboStep::MidUpAir, ConfirmEvent::HitConnected(Move::Uair)) => {
                self.clear(); Some(Decision::new(Intent::VanillaFallback, 3, "damage route complete: continue advantage"))
            }

            (ComboRoute::MidConfirm, ComboStep::NeedDownThrow, ConfirmEvent::DownThrowConnected) => {
                self.step = ComboStep::MidUpAir; self.expected = Some(Move::Uair); self.deadline = s.frame + 18;
                Some(Decision::new(Intent::FallingUpAir, 7, "mid-percent down throw: prefer up-air confirm candidate"))
            }
            (ComboRoute::MidConfirm, ComboStep::MidUpAir, ConfirmEvent::HitConnected(Move::Uair)) => {
                self.clear(); Some(Decision::new(Intent::VanillaFallback, 3, "mid confirm landed: maintain juggle advantage"))
            }

            (ComboRoute::HighKill, ComboStep::NeedDownThrow, ConfirmEvent::DownThrowConnected) => {
                self.step = ComboStep::HighFinisher; self.deadline = s.frame + 20;
                if s.near_edge() {
                    self.expected = Some(Move::Bair);
                    Some(Decision::new(Intent::ComboBackAir, 8, "high-percent edge confirm: back-air candidate"))
                } else {
                    self.expected = Some(Move::Cyclone);
                    Some(Decision::new(Intent::ComboCyclone, 10, "high-percent vertical confirm: cyclone candidate"))
                }
            }
            (ComboRoute::HighKill, ComboStep::HighFinisher, ConfirmEvent::HitConnected(Move::Bair))
            | (ComboRoute::HighKill, ComboStep::HighFinisher, ConfirmEvent::HitConnected(Move::Cyclone)) => {
                self.clear(); Some(Decision::new(Intent::VanillaFallback, 4, "kill-confirm attempt connected"))
            }

            (ComboRoute::UpThrow, ComboStep::NeedUpThrow, ConfirmEvent::UpThrowConnected) => {
                self.step = ComboStep::UpThrowFollowup; self.expected = Some(Move::Uair); self.deadline = s.frame + 18;
                Some(Decision::new(Intent::FallingUpAir, 7, "up throw connected: attempt human up-air follow-up"))
            }
            (ComboRoute::UpThrow, ComboStep::UpThrowFollowup, ConfirmEvent::HitConnected(Move::Uair)) => {
                self.clear(); Some(Decision::new(Intent::VanillaFallback, 3, "up-throw follow-up connected"))
            }
            _ => None,
        }
    }
}
