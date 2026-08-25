#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Situation { Ground, Air, Ledge, Offstage }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Grab, DownThrow, UpThrow,
    Dair, Nair, Uair, Fair, Bair, Zair,
    Dtilt, Utilt, Usmash,
    Fireball, UpB, Cyclone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmEvent {
    None,
    GrabConnected,
    DownThrowConnected,
    UpThrowConnected,
    HitConnected(Move),
    ComboBroken,
    OpponentStockLost,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HabitEvents {
    pub neutral_jump: bool,
    pub landing_shield: bool,
    pub roll_in: bool,
    pub panic_airdodge: bool,
    pub neutral_getup: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct FighterSnapshot {
    pub percent: f32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub situation: Situation,
    pub in_hitstun: bool,
    pub in_shield: bool,
    pub knocked_down: bool,
    pub stocks: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct FrameSnapshot {
    pub frame: u64,
    pub luigi: FighterSnapshot,
    pub opponent: FighterSnapshot,
    pub confirm: ConfirmEvent,
    pub habits: HabitEvents,
    pub incoming_threat: bool,
    pub opponent_at_ledge: bool,
    pub stage_center_x: f32,
}

impl FrameSnapshot {
    pub fn dx(&self) -> f32 { self.opponent.x - self.luigi.x }
    pub fn distance(&self) -> f32 {
        let dx = self.opponent.x - self.luigi.x;
        let dy = self.opponent.y - self.luigi.y;
        (dx * dx + dy * dy).sqrt()
    }
    pub fn near_edge(&self) -> bool { self.opponent.x.abs() > 45.0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    VanillaFallback,
    TakeCenter,
    Fireball,
    Grab,
    DownTilt,
    UpAir,
    BackAir,
    ShortHopZairFastFall,
    Shield,
    DriftToStage,
    FastFallToStage,
    Recover,
    AirDodge,
    TechChaseWait,
    LedgeTrapDownTilt,
    LedgeTrapFireball,
    Taunt,

    // Real combo/confirm actions. The adapter must execute normal legal inputs.
    ThrowDown,
    ThrowUp,
    ShortHopDair,
    FastFallNair,
    FallingUpAir,
    FallingZair,
    DashUpB,
    ComboBackAir,
    ComboCyclone,
}

#[derive(Clone, Copy, Debug)]
pub struct Decision {
    pub intent: Intent,
    pub commit_frames: u8,
    pub reason: &'static str,
}

impl Decision {
    pub const fn new(intent: Intent, commit_frames: u8, reason: &'static str) -> Self {
        Self { intent, commit_frames, reason }
    }
}
