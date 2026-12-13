//! Stable presentation contexts for recordings reused by unrelated game actions.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Context {
    SmokeBomb,
    Decoy,
    Grapple,
    Shuriken,
    SpeedScroll,
    Disguise,
    ProtectionCharm,
    FireBreath,
    Darts,
    SleepingGas,
    Dog,
    StealthKill,
    DrawWeapon,
    SheatheWeapon,
    CrouchRoll,
    Feint,
    StepUp,
}

impl Context {
    pub const ALL: [Self; 17] = [
        Self::SmokeBomb,
        Self::Decoy,
        Self::Grapple,
        Self::Shuriken,
        Self::SpeedScroll,
        Self::Disguise,
        Self::ProtectionCharm,
        Self::FireBreath,
        Self::Darts,
        Self::SleepingGas,
        Self::Dog,
        Self::StealthKill,
        Self::DrawWeapon,
        Self::SheatheWeapon,
        Self::CrouchRoll,
        Self::Feint,
        Self::StepUp,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::SmokeBomb => "t1-smoke-bomb",
            Self::Decoy => "t1-decoy",
            Self::Grapple => "t1-grapple",
            Self::Shuriken => "t1-shuriken",
            Self::SpeedScroll => "t1-speed-scroll",
            Self::Disguise => "t1-disguise",
            Self::ProtectionCharm => "t1-protection-charm",
            Self::FireBreath => "t1-fire-breath",
            Self::Darts => "t1-darts",
            Self::SleepingGas => "t1-sleeping-gas",
            Self::Dog => "t1-dog",
            Self::StealthKill => "t1-stealth-kill",
            Self::DrawWeapon => "t1-draw-weapon",
            Self::SheatheWeapon => "t1-sheathe-weapon",
            Self::CrouchRoll => "t1-crouch-roll",
            Self::Feint => "t1-feint",
            Self::StepUp => "t1-step-up",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SmokeBomb => "T1 · Smoke bomb",
            Self::Decoy => "T1 · Decoy scroll",
            Self::Grapple => "T1 · Grappling hook",
            Self::Shuriken => "T1 · Shuriken",
            Self::SpeedScroll => "T1 · Speed scroll",
            Self::Disguise => "T1 · Disguise / camouflage scroll",
            Self::ProtectionCharm => "T1 · Protection charm",
            Self::FireBreath => "T1 · Fire breath",
            Self::Darts => "T1 · Eight-way shuriken",
            Self::SleepingGas => "T1 · Sleeping gas",
            Self::Dog => "T1 · Dog summon",
            Self::StealthKill => "T1 · Stealth kill",
            Self::DrawWeapon => "T1 · Draw weapon",
            Self::SheatheWeapon => "T1 · Sheathe weapon",
            Self::CrouchRoll => "T1 · Crouching roll",
            Self::Feint => "T1 · Feint",
            Self::StepUp => "T1 · Step-up",
        }
    }
}
