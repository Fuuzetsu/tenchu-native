#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Page {
    #[default]
    General,
    Graphics,
    Overlays,
    Movement,
    Vibration,
    Camera,
    PlayerModel,
    Assets,
    ModelRefinement,
    SecondaryMotion,
    Lighting,
    Sky,
    Time,
    Weather,
    Water,
    ImageEffects,
    PersistentEffects,
    ContactEffects,
    Simulation,
    EnemyBehavior,
    Bleeding,
    Actor,
    Experiment,
    Tenchu2,
}

impl Page {
    pub const ALL: [Self; 24] = [
        Self::General,
        Self::Graphics,
        Self::Overlays,
        Self::Movement,
        Self::Vibration,
        Self::Camera,
        Self::PlayerModel,
        Self::Assets,
        Self::ModelRefinement,
        Self::SecondaryMotion,
        Self::Lighting,
        Self::Sky,
        Self::Time,
        Self::Weather,
        Self::Water,
        Self::ImageEffects,
        Self::PersistentEffects,
        Self::ContactEffects,
        Self::Simulation,
        Self::EnemyBehavior,
        Self::Bleeding,
        Self::Actor,
        Self::Experiment,
        Self::Tenchu2,
    ];

    pub fn group(self) -> &'static str {
        match self {
            Self::General | Self::Graphics | Self::Overlays => "Essentials",
            Self::Movement | Self::Vibration | Self::Camera => "Input & camera",
            Self::PlayerModel | Self::Assets | Self::ModelRefinement | Self::SecondaryMotion => {
                "Appearance"
            }
            Self::Lighting
            | Self::Sky
            | Self::Time
            | Self::Weather
            | Self::Water
            | Self::ImageEffects
            | Self::PersistentEffects
            | Self::ContactEffects => "World & effects",
            Self::Simulation | Self::EnemyBehavior | Self::Bleeding => "Gameplay",
            Self::Actor | Self::Experiment | Self::Tenchu2 => "Practice",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Graphics => "Graphics",
            Self::Overlays => "Overlays",
            Self::Camera => "Camera",
            Self::Actor => "Teleport / actor",
            Self::Simulation => "Simulation",
            Self::Lighting => "Lighting",
            Self::Assets => "Visual assets",
            Self::Sky => "Sky lighting",
            Self::ImageEffects => "Image effects",
            Self::PlayerModel => "Player model",
            Self::PersistentEffects => "Persistent effects",
            Self::Time => "Time of day",
            Self::Weather => "Weather",
            Self::Water => "Water",
            Self::ModelRefinement => "Model refinement",
            Self::SecondaryMotion => "Secondary motion",
            Self::Experiment => "Experiment",
            Self::ContactEffects => "Contact effects",
            Self::Vibration => "Vibration",
            Self::Movement => "Movement",
            Self::EnemyBehavior => "Enemy behavior",
            Self::Bleeding => "Bleeding",
            Self::Tenchu2 => "Tenchu 2",
        }
    }

    pub fn uses_models(self) -> bool {
        matches!(self, Self::Actor | Self::PlayerModel)
    }

    pub fn offset(self, direction: i32) -> Self {
        Self::ALL[(self as i32 + direction).rem_euclid(Self::ALL.len() as i32) as usize]
    }
}
