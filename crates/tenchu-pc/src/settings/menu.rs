mod page;
pub use page::Page;

use super::Settings;
use crate::{campaign::Action, debug::Debug};
use tenchu_core::effects::RumbleAction;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Taizen(super::taizen::Control),
    Tenchu2Difficulty,
    Tenchu2Cinematics,
    Tenchu2Missions,
    Tenchu2Diagnostics,
    Tenchu2Launcher,
    Dismemberment,
    HeadRest,
    SaExecutionScene,
    SeverStealth,
    NativeStealthHead(usize),
    RfdStealthHead(usize),
    RfdDeathChance,
    RfdBody(usize),
    RfdMoveset(usize),
    RfdWeapon(usize),
    RfdVoice(usize),
    RfdExtraVoices,
    SeverDive,
    SeverArms,
    SeverSide,
    PlayerDismemberment,
    PlayerSeverHead,
    PlayerSeverArms,
    PlayerSeverSide,
    SeveredBlood,
    SeveredStyle,
    SeveredSeconds,
    Bleeding,
    BleedingDetails,
    BleedChance,
    BleedSeconds,
    BleedDamage,
    BandageLoadout,
    Bandages,
    UseBandage,
    MedicineBleeding,
    StateSlot,
    SaveState,
    LoadState,
    RewindHistory,
    RewindSpeed,
    Rewind,
    CameraRelative,
    CircleAction,
    GuardControls,
    BackSpecial,
    StealthChoice,
    CorpseDragging,
    EnemyExecutions,
    ExecutionRange,
    ExecutionVariants,
    ExecutionPolearmDemon,
    ExecutionDecapitation,
    ExecutionAnimations,
    NativeStealthTerrain,
    GuardDraw,
    UnarmedGuard,
    AnalogWalking,
    WalkThreshold,
    Sheathing,
    DoubleGuard,
    UnarmedAttacks,
    PreferT2Fists,
    UnarmedStyle,
    HeroUnarmedStyle(usize),
    SheathedSpeed,
    SheathedVisibility,
    SheathedDamage,
    SheathedOneHit,
    StaySheathed,
    StayUnarmed,
    AlignAim,
    MouseSensitivity,
    StickSensitivity,
    StickDeadzone,
    InvertCameraX,
    InvertCameraY,
    FollowDistance,
    RecenterOrbit,
    Randomizer,
    RememberExperiment,
    RememberItems,
    ReduceItemCounts,
    GodMode,
    Stealth,
    ClickTeleport,
    Inventory(usize),
    GiveItems,
    ClearItems,
    Armor,
    HairMotion,
    BodyMotion,
    ClothMotion,
    EquipmentMotion,
    MotionStrength,
    MotionResponse,
    MotionWind,
    CharacterRefinement,
    HeroModels,
    RikimaruSheath,
    StowUnarmedKills,
    KagamiCape,
    KagamiShoulders,
    HideCinematicBars,
    RecoverEyes,
    StealthCamera,
    StealthBlur,
    WallOverlap,
    HudArt,
    FoliageDetail,
    GrappleDetail,
    ContactSparks,
    Lightning,
    Gunfire,
    SparkDensity,
    ContactSplashes,
    ContactScatter,
    FallingLeaves,
    LeafDensity,
    VegetationVariation,
    Water,
    WaterReflective,
    WaterRipples,
    WaterReflections,
    WaterFlow,
    WaterFoam,
    WaterSpray,
    WaterDetail,
    Weather,
    WeatherAmount,
    WeatherWind,
    WeatherHeading,
    WeatherQuality,
    WeatherDistance,
    Wetness,
    RainReflections,
    PuddleCoverage,
    PoolingSpeed,
    RainHaze,
    RainStreaks,
    RunoffAmount,
    SnowCover,
    SnowDrift,
    Footprints,
    BakedSnowFootprints,
    StormLightning,
    StormBolts,
    StormInterval,
    StormThunder,
    ThunderStyle,
    RainVolume,
    WindVolume,
    FootprintSeconds,
    ClearFootprints,
    ClearWeather,
    RoofRunoff,
    TimeClock,
    IndoorLighting,
    TimeOfDay,
    TimeSpeed,
    SunStrength,
    MoonStrength,
    DayAmbient,
    NightAmbient,
    SunPath,
    DayRelighting,
    BloodPreset,
    BloodHit,
    BloodDrips,
    BloodDeath,
    BloodGround,
    BloodRetain,
    BloodFadeSeconds,
    BloodWaterSeconds,
    BloodWaterFlow,
    BloodConform,
    BloodModels,
    BloodWeapons,
    WeaponBloodMetalOnly,
    WeaponBloodCoverage,
    WeaponBloodFlow,
    WeaponReflections,
    BloodRunoff,
    BloodyFootprints,
    CorpseSmears,
    BloodPlayerDeath,
    BloodAmount,
    BloodDeathSize,
    BloodSeconds,
    BloodSpurts,
    DeathGush,
    GushStyle,
    GushSeconds,
    BloodMarks,
    BloodMemory,
    ClearBlood,
    PlayerModel,
    ModelMoveset,
    MovesetModel,
    CombatStyle(usize),
    WeaponModel,
    VoiceModel,
    ModelPlayerMovement,
    ModelNoIdleTaunts,
    ModelStealthKills,
    MixStealthKills,
    AlternateDeathChance,
    DeathSource,
    ReloadModels,
    Preset,
    GameplayPreset,
    Retro,
    Interpolation,
    PhotoMode,
    Fps,
    Performance,
    Focus,
    MenuPause,
    MusicWhilePaused,
    MenuButtons,
    #[cfg(not(target_arch = "wasm32"))]
    StartupGame,
    UsTitle,
    OpeningMovie,
    RnkCredits,
    MissionHints,
    RnkItems,
    RnkOptions,
    T2GameOver,
    WaitAfterDeath,
    LiveDeathScene,
    ShopLighting,
    Fullscreen,
    Vsync,
    Hud,
    TrialTimer,
    Volume,
    BurningSpatial,
    BurningVolume,
    BurningRange,
    Vibration,
    VibrationIntensity,
    VibrationAction(RumbleAction),
    #[cfg(not(target_arch = "wasm32"))]
    RfdVibration(tenchu_rfd::Pulse),
    #[cfg(not(target_arch = "wasm32"))]
    KurenaiVibration(tenchu_kurenai::input::Pulse),
    Reset,
    Fog,
    FogDistance,
    DistantDoors,
    Textures,
    Shading,
    Exposure,
    Filtering,
    Magnification,
    SurfaceDetail,
    SurfaceStrength,
    Antialiasing,
    RenderResolution,
    Hitboxes,
    SoundTriggers,
    Sight,
    SightStance,
    Collision,
    CollisionOnly,
    Patrols,
    Events,
    Labels,
    Xray,
    Trail,
    FreeCamera,
    FlightSpeed,
    Fov,
    FocusPlayer,
    FocusActor,
    FollowActor,
    Overhead,
    SaveCamera,
    RestoreCamera,
    Actor,
    InspectActor,
    Target(usize),
    PlayerPosition,
    CameraPosition,
    SnapFloor,
    Teleport,
    PickTeleport,
    SpawnActor,
    MoveActor,
    RemoveActor,
    KillActor,
    ClickKill,
    ActorPosition,
    PickActorPosition,
    Pause,
    Step,
    Speed,
    SightDistance,
    KeepEnemiesActive,
    IndependentAttacks,
    QuickShurikenDodge,
    StrictCorpseSight,
    DetectionDamage,
    DetectionDamageLimit,
    MultiTargetAttacks,
    FullEnemyMeleeDamage,
    AttackAssist,
    BehaviorProfiles,
    BehaviorCombat,
    BehaviorShuriken,
    BehaviorIdle,
    BehaviorQuickTurns,
    BehaviorProgression,
    BehaviorSeed,
    ActorCombat,
    ActorIdle,
    ReinforcementsPerCall,
    RandomReinforcements,
    WitnessedKillReinforcements,
    ReinforcementLimit,
    RfdFastLoading,
    RfdWidescreen,
    RfdAllAreas,
    RfdUnlockMultiplayer,
    CutsceneSpeed,
    Screenshot,
    ResetTweaks,
    Lighting,
    Shadows,
    FireLights,
    LightRadius,
    LightIntensity,
    LightAmbient,
    LightResolution,
    LightCount,
    ShadowCount,
    ShadowSoftness,
    LightSourceSize,
    FlameMotion,
    HeatShimmer,
    LampLights,
    LightMarkers,
    FocusLight,
    DebugLight,
    PlaceLight,
    PlayerLight,
    FollowLight,
    LightAxis(usize),
    BlobShadows,
    RfdStencilShadows,
    ShadowPreview,
    AssetPack,
    SharpText,
    SubtitleLanguage,
    EnglishShuriken,
    ReloadAssets,
    Upscale,
    SmoothModels,
    ModelDetail,
    SkyTint,
    DirectionalIntensity,
    DirectionalColor,
    DirectionalAzimuth,
    DirectionalElevation,
    DirectionalRadius,
    DirectionalResolution,
    Post,
    Bloom,
    BloomThreshold,
    Occlusion,
    OcclusionRadius,
    Filmic,
    Contrast,
    Saturation,
    Temperature,
    Gamma,
    Vignette,
    Sharpen,
    FogTint,
    Haze,
    KurenaiCharacterShadows,
    KurenaiStageBlur,
    KurenaiCompactFlames,
    KurenaiPlayerPools,
    KurenaiWidescreen,
    KurenaiSplit,
    KurenaiPartnerMarker,
    KurenaiMenuGuide,
    KurenaiEnglishMenus,
    KurenaiEnglishSubtitles,
    KurenaiRepeatJumps,
    KurenaiBody(usize),
    KurenaiWeapon(usize),
    KurenaiVoice(usize),
    KurenaiAllAreas,
    KurenaiHudSize,
    KurenaiPlayer,
    KurenaiHealth,
    KurenaiSkills,
}

impl Item {
    pub fn button(self) -> bool {
        if let Self::Taizen(control) = self {
            return control.button();
        }
        matches!(
            self,
            Self::MoveActor
                | Self::ActorPosition
                | Self::Tenchu2Missions
                | Self::Tenchu2Diagnostics
                | Self::Tenchu2Launcher
                | Self::UseBandage
                | Self::Reset
                | Self::RecenterOrbit
                | Self::Randomizer
                | Self::SaveState
                | Self::LoadState
                | Self::Rewind
                | Self::KurenaiHealth
                | Self::GiveItems
                | Self::ClearItems
                | Self::ClearBlood
                | Self::ClearFootprints
                | Self::ClearWeather
                | Self::ReloadModels
                | Self::FocusPlayer
                | Self::FocusActor
                | Self::Overhead
                | Self::SaveCamera
                | Self::RestoreCamera
                | Self::PlayerPosition
                | Self::CameraPosition
                | Self::Teleport
                | Self::PickTeleport
                | Self::KillActor
                | Self::Pause
                | Self::Step
                | Self::Screenshot
                | Self::ResetTweaks
                | Self::PlaceLight
                | Self::PlayerLight
                | Self::ShadowPreview
                | Self::ReloadAssets
                | Self::FocusLight
        )
    }
}

pub struct Row {
    pub item: Item,
    pub label: &'static str,
    pub value: String,
    pub help: &'static str,
}

#[derive(Default)]
pub struct Menu {
    pub(crate) index: super::overlay::index::Index,
    pub(crate) search: super::overlay::search::Search,
    pub(crate) tools: super::overlay::tools::Focus,
    pub enemy_replacements: crate::enemy_replacements::Editor,
    pub kurenai_patrols: crate::enemy_replacements::kurenai::Editor,
    pub(crate) combat_sounds: crate::audio::replacements::Editor,
    pub weather_preview_seconds: u16,
    pub campaigns: crate::campaign_saves::Manager,
    pub touch_controls: bool,
    pub(crate) layout_editor: Option<crate::touch::Editor>,
    pub model_picker: bool,
    pub(crate) cast: super::overlay::cast::Cast,
    pub(crate) mix_editor: Option<super::mix::Editor>,
    pub open: bool,
    pub row: usize,
    pub hovered: Option<Item>,
    pub page: Page,
    pub notice: String,
    pub edit: Option<(Item, String)>,
    pub reveal_row: bool,
    pub(crate) reveal_top: bool,
    pub(crate) details: Option<Item>,
    pub player_models: Vec<(String, String)>,
    pub moveset_models: Vec<(String, String)>,
    pub moveset_search: String,
    pub weapon_models: Vec<(String, String)>,
    pub voice_models: Vec<(String, String)>,
    pub weapon_search: String,
    pub voice_search: String,
    pub model_directory: String,
    pub spawn_model: String,
    pub actor_models: Vec<(String, String)>,
    pub spawn_search: String,
    pub spawn_yaw: i16,
    pub artwork_status: String,
    pub artwork_generation: u64,
}

fn on(value: bool) -> String {
    if value { "On" } else { "Off" }.into()
}

// Player appearance uses archive slots. F6 selects equipment separately.
pub(super) const BORROWED_MOVES: &str = "Borrow movement, attack poses and strike power from a connected game. The current game keeps its timing, reach, scripted actions and special techniques. Online play uses original moves.";
pub(crate) const KURENAI_BODIES: [(Option<u16>, &str); 9] = [
    (None, "Equipped outfit"),
    (Some(0), "Rin · Original"),
    (Some(1), "Rin · Alternate 1"),
    (Some(2), "Rin · Armor"),
    (Some(5), "Ayame · Original"),
    (Some(6), "Ayame · Alternate 1"),
    (Some(7), "Ayame · Armor"),
    (Some(8), "Ayame · Alternate 2"),
    (Some(9), "Ayame · Alternate 3"),
];

// Japanese weapon kinds with the grip at the origin and the blade on Z.
// Kind 4 duplicates 2. Bows, spears and wrist mounts use different grips.
pub(crate) const KURENAI_WEAPONS: [(Option<u16>, &str); 15] = [
    (None, "Equipped weapon"),
    (Some(0), "Hidden"),
    (Some(1), "Rin’s sword"),
    (Some(2), "Ayame’s short blade"),
    (Some(17), "Dagger"),
    (Some(23), "Short blade"),
    (Some(33), "Tasseled blade"),
    (Some(34), "Short sword"),
    (Some(9), "Long sword"),
    (Some(10), "Curved sword"),
    (Some(11), "Curved sword with guard"),
    (Some(14), "Cane sword"),
    (Some(15), "Straight sword"),
    (Some(18), "Long katana"),
    (Some(21), "Katana"),
];

pub(crate) const KURENAI_VOICES: [&str; 2] = ["Rin", "Ayame"];

pub(crate) fn kurenai_outfits(
    hero: tenchu_assets::kurenai::player::Hero,
) -> &'static [&'static str] {
    const LABELS: &[&str] = &[
        "Original",
        "Alternate 1",
        "Armor",
        "Alternate 2",
        "Alternate 3",
    ];
    match hero {
        tenchu_assets::kurenai::player::Hero::Rin => &LABELS[..3],
        tenchu_assets::kurenai::player::Hero::Ayame => LABELS,
    }
}

pub fn rows(page: Page, s: &Settings, d: &Debug, paused: bool) -> Vec<Row> {
    rows_for(super::runtime::Runtime::Gaisen, page, s, d, paused)
}

pub(super) fn rfd_voice(index: usize) -> String {
    if index == 0 {
        "Original".into()
    } else {
        tenchu_assets::darkness::sounds::label(index, true)
    }
}

pub(super) fn sample_label(samples: u32) -> String {
    if samples == 1 {
        "Off".into()
    } else {
        format!("{samples}x")
    }
}

pub fn rows_for(
    runtime: super::runtime::Runtime,
    page: Page,
    s: &Settings,
    d: &Debug,
    paused: bool,
) -> Vec<Row> {
    let bleeding = if runtime == super::runtime::Runtime::Darkness {
        s.rfd_bleeding
    } else if runtime == super::runtime::Runtime::Kurenai {
        super::gameplay::kurenai_bleeding(s, d)
    } else {
        s.bleeding
    };
    let escalation = if runtime == super::runtime::Runtime::Darkness {
        s.rfd_damage_escalation
    } else if runtime == super::runtime::Runtime::Kurenai {
        super::gameplay::kurenai_options(s, d).damage_escalation
    } else {
        s.damage_escalation
    };
    let behavior = if runtime == super::runtime::Runtime::Darkness {
        s.rfd_behavior
    } else if runtime == super::runtime::Runtime::Kurenai {
        super::gameplay::kurenai_options(s, d).behavior
    } else {
        s.behavior_profiles
    };
    let (call, limit) = if runtime == super::runtime::Runtime::Darkness {
        (s.rfd_reinforcement_call, s.rfd_reinforcement_limit)
    } else if runtime == super::runtime::Runtime::Kurenai {
        let opts = super::gameplay::kurenai_options(s, d);
        (opts.reinforcement_call, opts.reinforcement_limit)
    } else {
        (s.reinforcement_call, s.reinforcement_limit)
    };
    let xbox = runtime == super::runtime::Runtime::Darkness;
    let ps2_actions = (runtime == super::runtime::Runtime::Kurenai)
        .then(|| super::gameplay::kurenai_options(s, d).actions);
    let executions = if xbox {
        s.rfd_executions
    } else {
        s.enemy_executions
    };
    let cuts = if xbox {
        s.rfd_dismemberment
    } else {
        s.dismemberment
    };
    let sheath = if xbox {
        s.rfd_sheathing
    } else if let Some(actions) = ps2_actions {
        actions.sheathing.controls
    } else {
        s.sheathing
    };
    let walking = if xbox {
        s.rfd_walking
    } else if runtime == super::runtime::Runtime::Kurenai {
        super::gameplay::kurenai_walking(s, d)
    } else {
        s.walking
    };
    let gameplay = || {
        let preset =
            super::gameplay::current_for(runtime, s, d).map(|i| &super::gameplay::PRESETS[i]);
        (Item::GameplayPreset, "Gameplay preset", preset.map_or("Custom", |p| p.name).into(),
            preset.map_or("Group enemy activation, sight, cutscene shortcut and practice tools. Graphics and inventory stay unchanged.", |p| p.help))
    };
    let mut entries = match page {
        Page::Tenchu2 => vec![
            (
                Item::Tenchu2Cinematics,
                "Cutscene language",
                if d.tenchu2_english_cinematics {
                    "English · Europe"
                } else {
                    "Japanese · Original"
                }
                .into(),
                "Choose before the next scene, movie or narration. English requires your connected European T2 disc. 3D scenes use its camera, dialogue, regional edits and 25 Hz timing, including the uncensored Toda execution. Campaign and opening/title movies use their own complete video, audio and encoded timing. Missing or unsupported resources fall back to Japanese. Chapter introductions and the prologue use the European narration, artwork and timing; their calligraphy remains Japanese. English subtitles, Japanese captions over English scenes and training narration are not included. Gameplay Player voice is independent; graphics presets do not change this choice.",
            ),
            (
                Item::Tenchu2Difficulty,
                "Difficulty",
                format!("{:?}", d.tenchu2_difficulty),
                "Change native T2 difficulty now, in a mission or menu. Normal is the default. Keeps health, positions, current AI assignments and timers; later decisions use the chosen source difficulty. Retained through areas, retries and saved states. New randomizer rolls use their seeded difficulty. Graphics presets do not change it.",
            ),
            (
                Item::Tenchu2Missions,
                "JP mission selection",
                "Open".into(),
                "Leave the current mission and open Tenchu 2 Japan's original mission selector.",
            ),
            (
                Item::Tenchu2Diagnostics,
                "Integration diagnostics",
                "Open".into(),
                "Inspect the native JP objective, actors, current scene and integration status.",
            ),
            (
                Item::Tenchu2Launcher,
                "Quick launcher · F6",
                "Open".into(),
                "Open mission selection when you started from the Tenchu 2 disc. From Gaisen, return to its quick launcher. Closes the developer preview.",
            ),
        ],
        Page::Bleeding => vec![
            (
                Item::Bleeding,
                "Player bleeding",
                on(bleeding.enabled),
                "Optional gameplay: enemy melee and piercing projectiles can cause blood loss. Refreshes duration instead of stacking, leaves at least 1 HP, and pauses during scripted scenes. Cosmetic blood settings are independent. Disables input-only recordings and TRIAL records.",
            ),
            (
                Item::BleedingDetails,
                "Detailed bleeding status",
                on(s.bleeding_details),
                "Off: a red drop beside health appears only while bleeding. On: show the detailed status and countdown. Bandage stock stays in the item selector; select with L2/R2 and use Triangle, or quick-use with B (rebind in Controls).",
            ),
            (
                Item::BleedChance,
                "Chance per damaging hit",
                format!("{}%", bleeding.chance),
                "0–100%. Blocked hits, god mode, fire, explosions and fall damage do not start bleeding. Uses a separate seeded generator.",
            ),
            (
                Item::BleedSeconds,
                "Bleeding duration",
                if bleeding.seconds == 0 {
                    "Until treated".into()
                } else {
                    format!("{} s", bleeding.seconds)
                },
                "0 means until treated; otherwise 1–120 seconds. Further wounds refresh this duration without increasing damage per second.",
            ),
            (
                Item::BleedDamage,
                "Blood loss per second",
                format!("{} HP", bleeding.damage),
                "0–20 HP per second; never reduces health below 1. God mode prevents blood loss. Changing cosmetic blood does not change this.",
            ),
            (
                Item::BandageLoadout,
                "Bandages per mission",
                bleeding.bandages.to_string(),
                "0–99 carried bandages on mission start, selectable with normal item controls. Does not replace any disc item or change campaign stock; does not refill the current mission.",
            ),
            (
                Item::MedicineBleeding,
                "Medicine also stops bleeding",
                on(bleeding.medicine),
                "Cures bleeding when the healing potion actually takes effect. Resurrection always cures bleeding.",
            ),
            (
                Item::Bandages,
                "Carried bandages",
                d.bandages
                    .map_or_else(|| "Disabled".into(), |n| n.to_string()),
                "Edit the current mission count for experiments (0–99). Only available with Player bleeding enabled.",
            ),
            (
                Item::UseBandage,
                "Use bandage",
                "Treat".into(),
                "Stops bleeding without healing; consumes one only when bleeding. Select Bandage with L2/R2 and use Triangle, or quick-use with B (rebind in Controls). Must be grounded and free to act. From here, treatment happens on the next gameplay tick.",
            ),
        ],
        Page::EnemyBehavior => vec![
            (
                Item::EnemyExecutions,
                "Enemy executions from behind",
                format!("{}%", executions.chance),
                "T1 gameplay option, off by default. Sword ninjas, kunoichi and their demon counterparts can execute you on their next attack from behind, within the chosen range on unobstructed flat ground. Uses your T1/T2 animations. Disables retail input recording.",
            ),
            (
                Item::ExecutionPolearmDemon,
                if xbox {
                    "Polearm guard executions"
                } else {
                    "Polearm demon executions"
                },
                on(executions.polearm_demon),
                "Also allow ONIKERAI, the naginata/halberd demon, to execute you. Off by default. Uses the selected male animation pairs and the rear-execution decapitation chance. KIMEN13, the sword demon, is already included with sword ninjas, kunoichi and female demons. Requires Enemy executions from behind above 0%.",
            ),
            (
                Item::ExecutionRange,
                "Enemy execution range",
                format!("{}%", executions.range_percent),
                "25–500% of the original close-range limit (enemy body width plus 1000 source units). Default 300% retains the expanded reach. Changes execution eligibility only; enemies still choose attacks with their existing AI. Walls, rear-facing and flat-ground checks always apply.",
            ),
            (
                Item::ExecutionVariants,
                "Enemy execution variants",
                if executions.variants {
                    "All animations"
                } else {
                    "Rear only"
                }
                .into(),
                "Use the matching rear execution, or choose among all available pairs using gameplay RNG (three in T1, seven in T2, including crouching, jumping and drawing/back-to-back kills). Every variant still requires an attack from behind. Does not change player execution selection.",
            ),
            (
                Item::ExecutionAnimations,
                "Enemy execution animations",
                if xbox {
                    super::RFD_EXECUTIONS[s.rfd_execution_animations].into()
                } else {
                    executions.animations.name().into()
                },
                "Choose T1 pairs, or import T2 Rikimaru/Tatsumaru pairs for katana ninjas and T2 Ayame pairs for kunoichi. T2 choices require your Japan or Europe disc imported in the Tenchu 2 menu. Player models and movesets stay independently selectable.",
            ),
            (
                Item::ExecutionDecapitation,
                "Enemy execution decapitation",
                format!("{}%", executions.decapitation),
                "Chance of losing your head during the rear execution animation only. Front, side, crouching, jumping and drawing/back-to-back animations keep the head attached. Applies to the enabled execution enemies: NINJAB, KUNOITI, KIMEN13 (sword demon) and ONIKUNO_EN, plus ONIKERAI only when Polearm demon executions is enabled. Ordinary combat deaths use the separate Player dismemberment settings in Persistent Effects.",
            ),
            (
                Item::BehaviorProfiles,
                "Enemy behavior profiles",
                on(behavior.enabled),
                "GAMEPLAY EDIT: optional decisions for ordinary guards. Original AI is the default. Story actors, bosses, civilians and animals are protected. Perception, damage and collision rules remain; disables input recording and TRIAL records.",
            ),
            (
                Item::BehaviorCombat,
                "Combat profile",
                behavior.combat.name().into(),
                "Coward retreats to seek one bounded reinforcement group per alert. Reckless rushes and attacks; Cautious retreats and waits for openings; Flanker sidesteps; Watchman adapts to distance, health and attacks. Seeded mix chooses per actor. Watchman shuriken is a separate option.",
            ),
            (
                Item::BehaviorShuriken,
                "Watchman shuriken",
                on(behavior.watchman_shuriken),
                "Gaisen only: eligible Watchman guards receive three separate shuriken, once per actor. Requires profiles; also applies to Watchmen in Seeded mix. Uses source aim, throw motions and projectiles outside melee reach, with the existing attack cooldown. Settings changes do not refill stock; a committed throw finishes if disabled. Saves and rewind restore the historical budget. Off by default.",
            ),
            (
                Item::BehaviorIdle,
                "Undetected behavior",
                behavior.idle.name().into(),
                "Keep authored behavior, follow an existing patrol route (look out if none), watch from one spot, or turn periodically toward the player. Sleeping guards and scripted actions retain their authored behavior.",
            ),
            (
                Item::BehaviorQuickTurns,
                "Patrol quick turns",
                on(behavior.quick_turns),
                "Allow the original rapid turnaround at the end of a patrol loop when Follow patrol is selected. Off turns naturally toward the next point.",
            ),
            (
                Item::BehaviorProgression,
                "Later-mission progression",
                on(behavior.progression),
                "Optional starting thresholds: Mission 6 on Easy, 4 on Normal, 2 on Hard. Earlier missions retain authored AI. Off applies to all missions; TRIAL maps always allow profiles.",
            ),
            (
                Item::BehaviorSeed,
                "Assignment seed",
                behavior.seed.to_string(),
                "Seeded mix uses actor ID, kind and this seed; it does not consume the game's RNG. The same stage/layout and seed reproduce the assignment. Savestates retain profiles and individual overrides.",
            ),
            (
                Item::Actor,
                "Selected actor",
                format!(
                    "#{} · {}",
                    d.selected_actor,
                    d.actor_combat.map_or("Inactive / protected", |p| p.name())
                ),
                "Choose a guard for individual overrides, or click an actor in the free camera. Global profiles must be enabled. Overrides last until retry and are included in savestates/rewind.",
            ),
            (
                Item::ActorCombat,
                "Guard combat override",
                d.actor_behavior
                    .map_or("Unavailable", |o| {
                        o.combat.map_or("Follow global", |p| p.name())
                    })
                    .into(),
                "Override only the selected living, non-story guard. Original keeps its authored combat; Follow global removes the override. R resets this guard to Follow global.",
            ),
            (
                Item::ActorIdle,
                "Guard idle override",
                d.actor_behavior
                    .map_or("Unavailable", |o| {
                        o.idle.map_or("Follow global", |p| p.name())
                    })
                    .into(),
                "Override only the selected guard's undetected behavior. Does not replace sleeping or scripted actions. R resets this guard to Follow global.",
            ),
            (
                Item::InspectActor,
                "Inspect selected actor",
                on(d.inspect_actor),
                "Show the selected actor's current state, motion and position.",
            ),
            (
                Item::FocusActor,
                "Focus selected actor",
                "Enter".into(),
                "Move the inspection camera to the selected guard. F2 returns to the game camera.",
            ),
        ],
        Page::Movement => vec![
            (
                Item::AnalogWalking,
                "Analog / modifier walking",
                on(walking.enabled),
                "GAMEPLAY EDIT: lightly tilt the movement stick to walk with NinjaA/Kunoichi motions; full tilt runs. Hold the rebindable Walk modifier for keyboard or D-pad walking (new bindings: Left Alt / left-stick click). Original weapons and combat remain. Forward movement only in classic controls; camera-relative walking supports any direction. Disables input recording and TRIAL records.",
            ),
            (
                Item::WalkThreshold,
                "Walk / run threshold",
                format!("{}%", walking.threshold),
                "Stick travel after the circular deadzone. Below this walks, above it runs, with a small margin to prevent jitter. The Walk modifier always walks. NPC walk speeds: Rikimaru 38, Ayame 31 units/tick; no extra sight or damage bonuses.",
            ),
            (
                Item::Sheathing,
                "Draw / sheathe weapons",
                on(sheath.enabled),
                "GAMEPLAY EDIT: press the rebindable Draw / sheathe action (H by default; assign a controller button under Controls). Uses NinjaB/Kunoichi animations; cannot interrupt attacks, injuries or jumps. Grounded attacks draw first; stealth kills and air attacks equip automatically. Off by default; disables input recording and TRIAL records.",
            ),
            (
                Item::DoubleGuard,
                "Double guard draws / sheathes",
                on(sheath.double_guard),
                "GAMEPLAY EDIT: in Gaisen, tap guard twice quickly with no other buttons to draw or stow weapons. Requires Draw / sheathe weapons and Circle Block / dodge or R1 guard controls. Uses the original six-tick input window from a free standing, moving or guarding stance. Held guard and directional dodges remain unchanged; crouching or unsafe presses are discarded. Off by default.",
            ),
            (
                Item::UnarmedAttacks,
                "Unarmed attacks while sheathed",
                on(sheath.unarmed),
                "GAMEPLAY EDIT: use the selected grounded unarmed moves while sheathed. Draw explicitly for blades; stealth kills and aerial attacks still draw. Existing armed movesets are retained. Off by default.",
            ),
            (
                Item::PreferT2Fists,
                "Tatsumaru fist sounds",
                on(s.prefer_t2_fists),
                "Use Tatsumaru’s swing and hit sounds from a connected Tenchu 2 disc for unarmed attacks in Gaisen. Off or without that disc, use the style’s own sounds with Onikage as fallback. Weapon and voice choices stay separate.",
            ),
            (
                Item::UnarmedStyle,
                "Default unarmed style",
                sheath.unarmed_style.name().into(),
                "Onikage uses your Gaisen disc. Tatsumaru and Wang Xiaohai import punches and kicks from Tenchu 2 Europe or Japan, with that edition's hit frames and striking limbs adapted to Gaisen combat. Import below first. All styles work with either hero; finish an unarmed attack before switching styles.",
            ),
            (
                Item::HeroUnarmedStyle(0),
                "Rikimaru unarmed style",
                s.hero_unarmed_styles[0]
                    .map_or("Follow default", |style| style.name())
                    .into(),
                "Remember this style for Rikimaru's campaign in both games, independent of his selected body or armed moveset. Follow default uses Default unarmed style. Import T2 moves below before using them in T1.",
            ),
            (
                Item::HeroUnarmedStyle(1),
                "Ayame unarmed style",
                s.hero_unarmed_styles[1]
                    .map_or("Follow default", |style| style.name())
                    .into(),
                "Remember this style for Ayame's campaign in both games, independent of her selected body or armed moveset. Follow default uses Default unarmed style. Import T2 moves below before using them in T1.",
            ),
            (
                Item::HeroUnarmedStyle(2),
                "Tatsumaru unarmed style",
                s.hero_unarmed_styles[2]
                    .map_or("Follow default", |style| style.name())
                    .into(),
                "Remember this style for Tatsumaru's native T2 campaign, independent of his selected body or armed moveset. Follow default uses Default unarmed style. This preference does not apply to a Tatsumaru body selected for another hero.",
            ),
            (
                Item::SheathedSpeed,
                "Sheathed movement speed",
                format!("{}%", sheath.speed),
                "Only while weapons are sheathed: scale forward/backward locomotion, including optional walking. 100% keeps original hero speeds; jumps, dashes, attacks and collision rules are unchanged.",
            ),
            (
                Item::SheathedVisibility,
                "Sheathed detection range",
                format!("{}%", sheath.visibility),
                "Only while sheathed: multiply guards' direct player sight range. 100% adds no benefit. Stacks with enemy sight-distance settings; shared alerts, corpse sight and line-of-sight rules are unchanged.",
            ),
            (
                Item::SheathedDamage,
                "Sheathed damage taken",
                format!("{}%", sheath.damage),
                "Only while sheathed: multiply health damage from melee and item/projectile hits. 100% adds no penalty. Does not amplify recoil, falling or ongoing poison; god mode still protects you.",
            ),
            (
                Item::SheathedOneHit,
                "Sheathed one-hit death",
                on(sheath.one_hit),
                "Optional challenge: any damaging melee or item/projectile hit is fatal while sheathed. Replaces the damage multiplier; god mode still protects you. Off by default.",
            ),
            (
                Item::StayUnarmed,
                "Stay sheathed for unarmed kills",
                on(sheath.stay_unarmed),
                "In T1 with Draw / sheathe enabled, keep stowed blades put away during and after an unarmed side kill or imported T2 unarmed counter. Armed kills still draw. Off by default.",
            ),
            (
                Item::StaySheathed,
                "Stay sheathed after damage",
                on(sheath.stay_sheathed),
                "Keep a stowed weapon sheathed after recovering from a hit or knockdown, including an enemy jumping into you without causing damage. Injury animations and damage still apply. Already-drawn weapons stay drawn. Off restores automatic drawing after recovery.",
            ),
            (
                Item::CircleAction,
                if xbox {
                    "Shift / Circle (Xbox B)"
                } else {
                    "Shift / Circle action"
                },
                if xbox {
                    match s.rfd_circle_action {
                        tenchu_core::input::CircleAction::Moveset => "Xbox layout",
                        tenchu_core::input::CircleAction::Crouch => "Crouch",
                        tenchu_core::input::CircleAction::Guard => "Block / grab",
                    }
                } else if let Some(actions) = ps2_actions {
                    match actions.circle {
                        tenchu_core::input::CircleAction::Moveset => "PS2 layout",
                        tenchu_core::input::CircleAction::Crouch => "Crouch",
                        tenchu_core::input::CircleAction::Guard => "Block / grab",
                    }
                } else {
                    s.circle_action.name()
                }
                .into(),
                "Default uses T2's block/dodge stance with T2 movesets and crouch with T1 movesets, independently of the displayed body. Circle holds the stance; directions dodge and R1 crouches. While settled against a wall, Circle plus a direction rolls away. By default, stowed weapons retain the stance and dodges but cannot block hits, matching retail T2. Enable Allow unarmed blocking below to change this. Crouch restores T1's Circle behavior. Rebind buttons under Controls. Graphical presets leave this gameplay setting unchanged.",
            ),
            (
                Item::GuardControls,
                if xbox {
                    "RB / R1 block and grab"
                } else if ps2_actions.is_some() {
                    "R1 guard / grab"
                } else {
                    "R1 guard / dash / roll"
                },
                on(if xbox {
                    s.rfd_guard_controls
                } else if let Some(actions) = ps2_actions {
                    actions.r1_guard
                } else {
                    s.guard_controls
                }),
                "GAMEPLAY EDIT: hold the R1 binding to stand and block frontal melee attacks. Press a direction once to dash; hold crouch for a roll. Directions are relative to the character, including with camera-relative movement. Release and press again to repeat; cannot interrupt attacks, recoil or injuries. Applies when Circle is set to crouch. Rebind R1 under Controls (default controller RB, new keyboard bindings K). Off by default; disables input recording and TRIAL records.",
            ),
            (
                Item::GuardDraw,
                "Guard stance draws weapon",
                on(if xbox {
                    s.rfd_guard_draw
                } else if let Some(a) = ps2_actions {
                    a.sheathing.guard_draw
                } else {
                    s.guard_draw
                }),
                "With optional T1 R1 guard controls, automatically draw a sheathed weapon. Off keeps it sheathed; enable Allow unarmed blocking to block without drawing. The Circle block/dodge scheme keeps the selected moveset's stance without automatically drawing.",
            ),
            (
                Item::UnarmedGuard,
                "Allow unarmed blocking",
                on(if xbox {
                    s.rfd_unarmed_guard
                } else if let Some(a) = ps2_actions {
                    a.sheathing.unarmed_guard
                } else {
                    s.unarmed_guard
                }),
                "GAMEPLAY EDIT: block frontal melee hits in the guard stance with weapons stowed. Uses the active moveset's block reaction and recoil; does not draw weapons or protect against rear hits or projectiles. Works with T2 Block / dodge controls and T1's optional R1 guard. Independent of Unarmed attacks and Draw / sheathe weapons. Off preserves retail behavior; disables T1 input recording and TRIAL records.",
            ),
            (
                Item::CorpseDragging,
                "T1 corpse dragging",
                on(s.corpse_dragging),
                "GAMEPLAY EDIT: hold R1 + Circle near a settled human corpse, then use directions to pull it with T1's crouch walk. Release either button to let go. Walls, ledges, water, damage and leaving the ground stop dragging. Keeps the authored corpse pose; uses T1 movement rather than T2's carry animation. Blood smears are a separate visual option. Native T2 already has its own dragging.",
            ),
            (
                Item::BackSpecial,
                "Back + attack special",
                on(if xbox {
                    s.rfd_back_special
                } else if let Some(actions) = ps2_actions {
                    actions.back_special
                } else {
                    s.back_special
                }),
                "Hold Back and press attack with weapons drawn while standing or moving on the ground. Gaisen uses the selected moveset's original Up–Down–Square special; native T2 uses its backward-dodge backslash without requiring the dodge. Unsupported movesets retain their original attack. Native T2 requires Back without another direction, guard or crouch. Guard dodges, crouching, stealth kills and committed actions retain priority. Back is relative to the character after camera-relative mapping. Off preserves source controls; disables T1 input recording and TRIAL records.",
            ),
            (
                Item::StealthChoice,
                "Stealth-kill animation",
                if let Some(actions) = ps2_actions {
                    use tenchu_kurenai::practice::StealthStyle::*;
                    match actions.stealth_style {
                        Approach => "By approach",
                        Front => "Front",
                        Back => "Back",
                        Right => "Right",
                        Left => "Left",
                        FromAbove => "From above",
                        Uneven => "Uneven ground",
                    }
                } else {
                    match s.stealth_choice {
                        tenchu_core::game::executions::StealthChoice::Approach => "By approach",
                        tenchu_core::game::executions::StealthChoice::Front => "Front",
                        tenchu_core::game::executions::StealthChoice::Back => "Back",
                        tenchu_core::game::executions::StealthChoice::Right => "Right",
                        tenchu_core::game::executions::StealthChoice::Left => "Left",
                        tenchu_core::game::executions::StealthChoice::Falling => "T2 · From above",
                        tenchu_core::game::executions::StealthChoice::Crouching => "T2 · Crouch",
                        tenchu_core::game::executions::StealthChoice::Drawing => {
                            "T2 · Draw counter"
                        }
                    }
                }
                .into(),
                "Choose a paired animation for an eligible solo kill. T2 styles require native T2 or Import T2 stealth kills. From above selects the animation on a grounded target. T1 pairs fall back to the approach direction if a T2 style is selected. Native special situations take priority. Overrides disable T1 recording and TRIAL records.",
            ),
            (
                Item::NativeStealthTerrain,
                "T2 stealth kills tolerate terrain",
                on(s.native_stealth_terrain),
                "GAMEPLAY EDIT: allow grounded native T2 executions across height differences up to 500 units. Keep the pair level and correct nearby obstruction displacement by at most 500 units per axis, tolerating slight floating/clipping. Water, hazards, larger differences and lost pairings retain original rejection; falling executions are unchanged. Original behavior is the default.",
            ),
            (
                Item::CameraRelative,
                if xbox {
                    "Orbit camera controls"
                } else if ps2_actions.is_some() {
                    "Mouse camera"
                } else {
                    "Camera-relative controls"
                },
                on(if xbox {
                    s.rfd_camera_relative
                } else if ps2_actions.is_some() {
                    s.kurenai_mouse_camera
                } else {
                    s.navigation.camera_relative
                }),
                "Camera-relative movement with full left-stick direction. Right stick / held right mouse orbits; click right stick to recenter. Attack + direction selects a slash relative to your current facing, without turning first. Hold Left Ctrl / R1 and back to guard with a drawn weapon; modifier + left/right + attack selects side slashes regardless of camera angle. The Shift / Circle action setting selects crouch or block/dodge; guarded directions stay relative to the character. Recorded input tapes require classic controls.",
            ),
            (
                Item::AlignAim,
                "Start aiming toward camera",
                on(if xbox {
                    s.rfd_align_aim
                } else if let Some(actions) = ps2_actions {
                    actions.align_aim
                } else {
                    s.navigation.align_aim
                }),
                "With camera-relative controls, turn toward the camera view before entering grapple, item aim or look, and start at its vertical angle. Existing attacks and ongoing aim retain their controls.",
            ),
            (
                Item::MouseSensitivity,
                "Mouse sensitivity",
                format!("{}%", s.navigation.mouse_sensitivity),
                "Camera rotation while holding right mouse. 100% turns roughly 86 degrees per 1000 mouse counts.",
            ),
            (
                Item::StickSensitivity,
                "Right-stick sensitivity",
                format!("{}%", s.navigation.stick_sensitivity),
                "100% turns about 172 degrees per second at full deflection. Small deflections allow precise adjustment.",
            ),
            (
                Item::StickDeadzone,
                "Stick deadzone",
                format!("{}%", s.navigation.deadzone),
                "Circular deadzone for movement and camera sticks. Increase if the controller drifts.",
            ),
            (
                Item::InvertCameraX,
                "Invert camera horizontal axis",
                on(s.navigation.invert_x),
                "Reverse camera movement left and right for the mouse and right stick.",
            ),
            (
                Item::InvertCameraY,
                "Invert camera vertical axis",
                on(s.navigation.invert_y),
                "Invert vertical camera movement for both mouse and right stick.",
            ),
            (
                Item::FollowDistance,
                "Follow distance",
                s.navigation.distance.to_string(),
                "Preferred orbit distance. The camera pulls in around walls and eases out when clear.",
            ),
            (
                Item::RecenterOrbit,
                "Recenter behind player",
                "Recenter".into(),
                "Face the player's direction again. Shortcut: middle-click or click the right stick. Aim, grappling and cinematic cameras retain their original behavior; either stick can aim.",
            ),
        ],
        Page::Vibration => {
            let mut rows = vec![
                (
                    Item::Vibration,
                    "Controller vibration",
                    on(s.frontend.rumble),
                    "Enable controller motors. Shared with the original menu's vibration option; requires a controller with force feedback.",
                ),
                (
                    Item::VibrationIntensity,
                    "Global intensity",
                    format!("{}%", s.vibration.intensity),
                    "0-200%, multiplied by each action's strength. 100% preserves the original strength; 0 mutes all vibration. Motor output is capped at hardware maximum.",
                ),
            ];
            if runtime == super::runtime::Runtime::Darkness {
                #[cfg(not(target_arch = "wasm32"))]
                rows.extend(tenchu_rfd::Pulse::ALL.map(|pulse| {
                    let (label, help) = super::vibration::xbox_description(pulse);
                    (
                        Item::RfdVibration(pulse),
                        label,
                        format!("{}%", s.vibration.xbox_intensity(pulse)),
                        help,
                    )
                }));
            } else if runtime == super::runtime::Runtime::Kurenai {
                #[cfg(not(target_arch = "wasm32"))]
                rows.extend(tenchu_kurenai::input::Pulse::ALL.map(|pulse| {
                    let (label, help) = super::vibration::kurenai_description(pulse);
                    (
                        Item::KurenaiVibration(pulse),
                        label,
                        format!("{}%", s.vibration.kurenai_intensity(pulse)),
                        help,
                    )
                }));
            } else {
                rows.extend(RumbleAction::ALL.map(|action| {
                    let (label, help) = super::vibration::description(action);
                    (
                        Item::VibrationAction(action),
                        label,
                        format!("{}%", s.vibration.intensity(action)),
                        help,
                    )
                }));
            }
            rows
        }
        Page::ContactEffects => vec![
            (
                Item::GrappleDetail,
                "Detailed rope / hook",
                on(s.graphics.models.grapple),
                "Braided round rope and refined hook geometry. The original grapple path, timing and collisions are unchanged.",
            ),
            (
                Item::ContactSparks,
                "Modern sparks",
                on(s.graphics.effects.sparks),
                "Sharp impact bursts and hot trails for weapon blocks, clashes, metal impacts and grappling. T1 bonfires and burning characters gain small warm embers with soft fading trails. Moving impact sparks illuminate nearby surfaces when dynamic lighting is on. Cosmetic only.",
            ),
            (
                Item::Gunfire,
                "Modern gunfire",
                on(s.graphics.effects.gunfire),
                "Gunshots gain a brief muzzle flash and light, drifting smoke and impact flashes. Shot timing and damage stay unchanged.",
            ),
            (
                Item::Lightning,
                "Modern lightning",
                on(s.graphics.effects.lightning),
                "Mei-Oh's bolts gain bright cores, branching arcs and impact sparks. Dynamic lighting adds a brief blue flash; damage and timing stay original.",
            ),
            (
                Item::SparkDensity,
                "Spark amount",
                format!("{}%", s.graphics.effects.spark_density),
                "0-300% visual particles; does not consume gameplay RNG.",
            ),
            (
                Item::ContactSplashes,
                "Water contact splashes",
                on(s.graphics.effects.splashes),
                "Replace the original water sprite with droplets and ripples; nearby dry ground receives fading splash marks.",
            ),
            (
                Item::ContactScatter,
                "Footstep / landing scatter",
                on(s.graphics.effects.scatter),
                "Walk, run and land through snow, puddles and fallen petals/leaves. Amount follows movement; game rules remain unchanged.",
            ),
            (
                Item::FallingLeaves,
                if runtime == super::runtime::Runtime::Kurenai {
                    "Falling autumn leaves"
                } else {
                    "Falling petals / leaves"
                },
                on(s.graphics.effects.leaves),
                "Seasonal foliage drifts from tagged tree canopies, settles briefly, then fades. Wind redirects it.",
            ),
            (
                Item::LeafDensity,
                "Falling foliage amount",
                format!("{}%", s.graphics.effects.leaf_density),
                "0-200%; airborne and ground litter have bounded budgets.",
            ),
        ],
        Page::Experiment => {
            let mut rows = vec![
                (
                    Item::RememberExperiment,
                    "Remember Experiment toggles",
                    on(s.experiment.remember),
                    "Keep God mode, Never noticed, armour protection and click tools across stages, retries and restarts. Turn off to forget these switches after this stage. Disables input recording and TRIAL records.",
                ),
                (
                    Item::RememberItems,
                    "Remember item counts",
                    on(s.experiment.remember_items),
                    "Start each stage and retry with the counts you edit here. Each game keeps a separate list. Turn off to forget all lists and keep your current inventory. Disables input recording and TRIAL records.",
                ),
            ];
            if s.experiment.remember_items {
                rows.push((
                    Item::ReduceItemCounts,
                    "Reduce counts on use",
                    on(s.experiment.reduce_item_counts),
                    "Spend items normally until the next stage or retry. Turn off to hold edited counts at their saved values during play. Untouched items always work normally.",
                ));
            }
            if runtime == super::runtime::Runtime::Kurenai {
                if d.kurenai.seeded {
                    rows.clear();
                }
                rows.push((
                    Item::KurenaiHealth,
                    "Refill health",
                    "Refill".into(),
                    "Restore the selected living player's current health to their maximum.",
                ));
                rows.push((Item::KurenaiSkills,"All techniques",on(d.kurenai.skills),"Temporarily unlock the selected hero's native techniques for this mission. Story progress and the save card stay unchanged."));
            }
            rows.extend([
                (
                    Item::GodMode,
                    "God mode",
                    on(d.god_mode),
                    "Prevent combat and fall damage. Hit reactions still play; enabling does not refill health.",
                ),
                (
                    Item::Stealth,
                    "Never noticed",
                    on(d.stealth),
                    "Enemies ignore the player and return to their idle/patrol behavior. Cutscene scripts remain active.",
                ),
                (
                    Item::ClickTeleport,
                    "Click to teleport",
                    on(d.click_teleport),
                    "Close F1, then left-click a collision floor to move there. Works in the normal or free camera; Escape cancels the mode.",
                ),
                (
                    Item::ClickKill,
                    "Click to kill",
                    on(d.click_kill),
                    "GAMEPLAY EDIT: close F1, then click/tap an NPC to force its death, including bosses and invulnerable actors. Uses body hitboxes in the normal or free camera. Mission objectives can advance; Esc/Back cancels. Ends input recording; no TRIAL records.",
                ),
                (
                    Item::GiveItems,
                    "Give all equipment",
                    "10 each".into(),
                    "Refill mission equipment and the grappling hook. With Remember item counts enabled, this saves every slot for future stages.",
                ),
                (
                    Item::ClearItems,
                    "Clear equipment",
                    "Clear".into(),
                    "Empty carried equipment. Already active items finish normally. With Remember item counts enabled, future stages also start empty.",
                ),
                (
                    Item::Armor,
                    "Armour protection",
                    on(d.armor),
                    "Toggle the armour damage reduction. The equipped outfit is chosen when the mission loads.",
                ),
            ]);
            rows.extend(d.inventory.iter().map(|slot| (
                Item::Inventory(slot.id), slot.name, format!("{}", slot.count),
                if d.inventory_unlimited {
                    "0 removes the item. 255 is unlimited. Reset this slider to use the normal loadout from the next stage."
                } else {
                    "0 removes the item. Carry up to 255. The grappling hook is reusable. Reset this slider to use the normal loadout from the next stage."
                },
            )));
            rows
        }

        Page::SecondaryMotion => {
            let motion = &s.graphics.motion;
            vec![
                (
                    Item::HairMotion,
                    "Hair motion",
                    on(motion.hair),
                    "Bounded inertia on authored hair regions. The original pose, face, collision and gameplay stay unchanged.",
                ),
                (
                    Item::BodyMotion,
                    "Body motion",
                    on(motion.body),
                    "Bounded cosmetic inertia in custom model body regions. Fixed attachments and armour remain rigid; requires an authored model pack.",
                ),
                (
                    Item::ClothMotion,
                    "Loose cloth",
                    on(motion.cloth),
                    "Cosmetic follow-through on loose garment hems and Ayame's bow. Anchored portions remain attached.",
                ),
                (
                    Item::EquipmentMotion,
                    "Equipment flex",
                    on(motion.equipment),
                    "Restrained flex of supported carried equipment. Weapon animation and hitboxes remain original.",
                ),
                (
                    Item::MotionStrength,
                    "Motion strength",
                    format!("{}%", motion.strength),
                    "Scales the bounded displacement. Body, hair, clothing and equipment use separate authored limits.",
                ),
                (
                    Item::MotionResponse,
                    "Spring stiffness",
                    format!("{}%", motion.response),
                    "Higher values settle more quickly; lower values allow softer follow-through.",
                ),
                (
                    Item::MotionWind,
                    "Breeze",
                    format!("{}%", motion.wind),
                    "Gentle wind in tagged vegetation and enabled hair/cloth/equipment. Tree roots stay fixed and shadows follow the same deformation.",
                ),
            ]
        }
        Page::ModelRefinement => vec![
            (
                Item::HeroModels,
                "High-detail heroes",
                on(s.graphics.models.heroes),
                "Smooth subdivided hero silhouettes with finger creases, without inflating the body or shortening limbs. Covers T1 and T2 Rikimaru, Ayame and Tatsumaru outfits; uses installed HD artwork. Original rigs, attachments and gameplay stay unchanged. Custom models are retained.",
            ),
            (
                Item::CharacterRefinement,
                "Character surfaces",
                ["Original", "Refined", "Fine"][usize::from(s.graphics.models.characters)].into(),
                "Refine coarse character faces with welded subdivision and smooth normals. Open joint boundaries and original UV seams stay attached; custom replacement models are retained.",
            ),
            (
                Item::VegetationVariation,
                "Varied tree shapes",
                on(s.graphics.models.variation),
                "Stable per-tree crown shapes, proportions and branch asymmetry. Trunk bases stay anchored; collision remains original.",
            ),
            (
                Item::FoliageDetail,
                "Vegetation volume",
                [
                    "Original",
                    "Fuller",
                    "Dense",
                    "Botanical",
                    "Botanical dense",
                ][usize::from(s.graphics.models.foliage)]
                .into(),
                "Botanical adds folded leaf sprays around the original canopy and refines shrubs/trunks. Collision and AI visibility remain original.",
            ),
        ],
        Page::Water => {
            let water = &s.graphics.water;
            vec![
                (
                    Item::Water,
                    "Modern water",
                    on(water.enabled),
                    "Optional water shading, waterfall curves and spray. Material tags keep terrain, lava and water separate.",
                ),
                (
                    Item::WaterReflective,
                    "Reflective water",
                    on(water.reflective),
                    "Stronger angle-dependent sky sheen and reflections of local lights. Requires Modern water; does not mirror scene objects. Optional, off in all presets.",
                ),
                (
                    Item::WaterRipples,
                    "Ripple strength",
                    format!("{}%", water.ripples),
                    "Continuous world-space ripples and falling-water filaments; fades distant detail to avoid shimmer.",
                ),
                (
                    Item::WaterReflections,
                    "Reflection strength",
                    format!("{}%", water.reflections),
                    "Sky sheen and sun/moon highlights, plus local lights in Reflective water mode; does not mirror scene objects.",
                ),
                (
                    Item::WaterFlow,
                    "Visual flow",
                    format!("{}%", water.flow),
                    "Speed of extra ripples, foam and spray; original texture animation and gameplay are unchanged.",
                ),
                (
                    Item::WaterFoam,
                    "Foam",
                    format!("{}%", water.foam),
                    "Moving aerated waterfall streaks and spray; flat water has no artificial foam bands.",
                ),
                (
                    Item::WaterSpray,
                    "Waterfall spray",
                    format!("{}%", water.spray),
                    "Soft droplets and mist at open downstream edges of waterfall geometry.",
                ),
                (
                    Item::WaterDetail,
                    "Waterfall curves",
                    ["Original", "Curved", "Fine curves"][usize::from(water.detail)].into(),
                    "Subdivide and curve connected waterfall faces while pinning open boundaries. Original collision stays unchanged.",
                ),
            ]
        }

        Page::Weather => {
            let weather = &s.graphics.weather;
            vec![
                (
                    Item::Weather,
                    "Weather",
                    weather.mode.name().into(),
                    "Original retains mission weather. Random checks for rain or snow while clear. Rainstorms and snowstorms add lightning and thunder. Blizzards add blowing snow, mist and wind. Enemy sight changes require a separate Simulation setting.",
                ),
                (
                    Item::ClearWeather,
                    "Clear weather now",
                    "Clear".into(),
                    "Remove snow, wetness, puddles, tracks and particles immediately. Stops precipitation; select Rain or Snow to restart.",
                ),
                (
                    Item::WeatherAmount,
                    "Precipitation",
                    format!("{}%", weather.amount),
                    "Rain or snow density; shelter and surfaces stop falling particles.",
                ),
                (
                    Item::WeatherWind,
                    "Wind strength",
                    format!("{}%", weather.wind),
                    "Wind tilts rain and snow, wetting/dusting windward surfaces while roofs and walls shelter areas downwind. Gameplay is unchanged.",
                ),
                (
                    Item::StormLightning,
                    "Storm lightning strength",
                    format!("{}%", weather.lightning),
                    "Cloud flashes and optional visible bolts in Rainstorm/Snowstorm. Shelter blocks their light; 0 disables both without muting thunder.",
                ),
                (
                    Item::StormBolts,
                    "Visible storm bolts",
                    on(weather.storm_bolts),
                    "Distant branching bolts in the sky, occluded by roofs and terrain. Off keeps cloud flashes only; no gameplay damage or effects RNG changes.",
                ),
                (
                    Item::StormInterval,
                    "Storm lightning interval",
                    format!("{} s", weather.lightning_interval),
                    "Average time between storm flashes, with small independent random variation. Thunder follows each flash after a short distance delay.",
                ),
                (
                    Item::WindVolume,
                    "Blizzard wind volume",
                    format!("{}%", weather.wind_volume),
                    "Continuous gusting wind in Blizzard mode, following wind strength and muffling under shelter. No thunder or lightning; choose Snowstorm for those. Follows master/effects volume and pause. 0 disables.",
                ),
                (
                    Item::RainVolume,
                    "Rain ambience volume",
                    format!("{}%", weather.rain_volume),
                    "Continuous stereo rainfall in Rain/Rainstorm, following precipitation intensity and wind-driven shelter at the camera. Smoothly muffles under cover; follows master/effects volume and pause. 0 disables.",
                ),
                (
                    Item::ThunderStyle,
                    "Thunder sound",
                    match weather.thunder_style {
                        tenchu_audio::ThunderStyle::Simple => "Existing",
                        tenchu_audio::ThunderStyle::Rolling => "Rolling",
                        tenchu_audio::ThunderStyle::Retro => "Retro rolling",
                        tenchu_audio::ThunderStyle::Natural => "Natural",
                    }
                    .into(),
                    "Natural adds irregular cracks that recede into low rolling echoes. Existing and Rolling preserve earlier sounds; Retro rolling adds 8-bit/11 kHz coloration. Timing and volume stay separate.",
                ),
                (
                    Item::StormThunder,
                    "Storm thunder volume",
                    format!("{}%", weather.thunder),
                    "Synthesized thunder in Rainstorm/Snowstorm. Also follows the master/effects volume; 0 mutes it. Pauses with the game.",
                ),
                (
                    Item::WeatherHeading,
                    "Wind compass",
                    format!("{} deg", weather.heading),
                    "Direction rain and snow travel around the stage. Turning it changes which walls receive precipitation.",
                ),
                (
                    Item::WeatherQuality,
                    "Weather detail",
                    ["Low", "Medium", "High"][usize::from(weather.quality)].into(),
                    "Particle budget and shelter-map resolution. Low is useful for browsers and large windows.",
                ),
                (
                    Item::WeatherDistance,
                    "Particle distance",
                    if runtime == super::runtime::Runtime::Kurenai {
                        format!("{} m", weather.distance)
                    } else {
                        format!("{}k units", weather.distance)
                    },
                    "Near and distant precipitation share a bounded particle budget. Ground snow/wetness covers the whole stage independently.",
                ),
                (
                    Item::Wetness,
                    "Surface wetness",
                    format!("{}%", weather.wetness),
                    "Maximum surface wetness; builds in rain and dries slowly in clear weather.",
                ),
                (
                    Item::RainReflections,
                    "Wet reflections",
                    format!("{}%", weather.reflections),
                    "Strength of sky, sun/moon and nearby light highlights on wet surfaces and puddles. Lamp highlights need dynamic lighting; these are not mirror images of scenery.",
                ),
                (
                    Item::PuddleCoverage,
                    "Puddle coverage",
                    format!("{}%", weather.puddles),
                    "Shallow reflective patches and rain ripples on exposed, nearly level surfaces. Cosmetic coverage, without flooding or collision changes.",
                ),
                (
                    Item::PoolingSpeed,
                    "Pooling speed",
                    format!("{:.2}x", f32::from(weather.pooling) / 100.0),
                    "How quickly rain wets surfaces and forms puddles. 1x wets in about 20 seconds and pools over a minute at full rain; 10x is ten times faster. Drying stays gradual.",
                ),
                (
                    Item::RainHaze,
                    "Weather mist",
                    format!("{}%", weather.haze),
                    "Rain haze or dense cold mist in Blizzard mode obscures distant views independently of black fog. Sheltered sections of the view stay clearer. 0 keeps the air clear. Visual only: enemy detection is unchanged.",
                ),
                (
                    Item::RainStreaks,
                    "Rain streak visibility",
                    format!("{}%", weather.streaks),
                    "Brightness and width of falling rain and splashes, without increasing the particle budget.",
                ),
                (
                    Item::SnowCover,
                    "Snow cover",
                    format!("{}%", weather.snow),
                    "Snow builds on exposed upward surfaces and dusts windward walls. Sheltered and leeward surfaces stay clear; coverage melts when snow stops.",
                ),
                (
                    Item::SnowDrift,
                    "Snow drift softness",
                    format!("{}%", weather.snow_drift),
                    "Broaden snow shelter edges to approximate varying wind. High weather detail improves accuracy without sharpening tree silhouettes.",
                ),
                (
                    Item::Footprints,
                    "Snow footprints",
                    on(weather.footprints),
                    "Players and active humanoid enemies leave grounded tracks in snow at any camera distance. Fresh snowfall gradually covers them.",
                ),
                (
                    Item::BakedSnowFootprints,
                    "Tracks on existing snow",
                    on(weather.baked_snow),
                    "Allow footprints on the original snowy terrain in Missions 5 and 10, including TRIAL maps using those materials. Works with Original weather and replacement artwork; bare soil, stone and indoor floors stay clear. Requires Snow footprints. Enabled by modern presets.",
                ),
                (
                    Item::FootprintSeconds,
                    "Fresh-snow burial",
                    format!("{} s", weather.footprint_seconds),
                    "Time for full snowfall to cover tracks; lighter snow takes longer. Tracks also fade slowly when snowfall stops.",
                ),
                (
                    Item::ClearFootprints,
                    "Clear footprints",
                    "Clear".into(),
                    "Remove retained tracks without resetting snow coverage.",
                ),
                (
                    Item::RoofRunoff,
                    "Roof runoff",
                    on(weather.runoff),
                    "Raindrops run downhill on sloped roofs and drip from edges.",
                ),
                (
                    Item::RunoffAmount,
                    "Roof drip amount",
                    format!("{}%", weather.runoff_amount),
                    "Density of roof rivulets and recurring drips from exposed eaves. Scales with rainfall and accumulated wetness.",
                ),
            ]
        }

        Page::Time => {
            let sky = &s.graphics.sky;
            vec![
                (
                    Item::TimeClock,
                    "Sun / moon cycle",
                    on(sky.enabled),
                    "Optional moving sky and lighting; replaces the manual sky light while enabled.",
                ),
                (
                    Item::IndoorLighting,
                    "Keep indoor lighting",
                    on(sky.rfd_shelter),
                    "In Return from Darkness, roofs protect the original room lighting from the sun / moon cycle. With shadows enabled, direct light can still pass through openings. Turn off to apply the cycle everywhere.",
                ),
                (
                    Item::TimeOfDay,
                    "Start time",
                    format!("{:02}:{:02}", sky.time / 60, sky.time % 60),
                    "24-hour clock. Editing restarts the visual clock here; 06:00 sunrise, 18:00 sunset.",
                ),
                (
                    Item::TimeSpeed,
                    "Time lapse",
                    format!("{} min/s", sky.speed),
                    "Game minutes per second of simulation; 0 holds the selected time. Pausing also pauses the sky.",
                ),
                (
                    Item::SunStrength,
                    "Sun strength",
                    format!("{}%", sky.sun),
                    "Daylight intensity; sunrise and sunset fade smoothly.",
                ),
                (
                    Item::MoonStrength,
                    "Moon strength",
                    format!("{}%", sky.moon),
                    "Moonlight is weaker than sunlight at the same percentage.",
                ),
                (
                    Item::DayAmbient,
                    "Day ambient",
                    format!("{}%", sky.day_ambient),
                    "Diffuse sky light at midday; blends through twilight.",
                ),
                (
                    Item::NightAmbient,
                    "Night ambient",
                    format!("{}%", sky.night_ambient),
                    "Diffuse sky light at midnight; local lamps still fill shadows.",
                ),
                (
                    Item::SunPath,
                    "Sun path compass",
                    format!("{} deg", sky.heading),
                    "Rotate the whole sun and moon path around the stage.",
                ),
                (
                    Item::DayRelighting,
                    "Daylight relighting",
                    format!("{}%", sky.relighting),
                    "Fade the original baked night shading in daylight; texture artwork and actual moving shadows remain.",
                ),
                (
                    Item::Shadows,
                    "Dynamic shadows",
                    on(s.graphics.lighting.shadows),
                    "Cast shadows from models, weapons and scenery as the light moves.",
                ),
                (
                    Item::DirectionalResolution,
                    "Sky shadow resolution",
                    s.graphics.lighting.directional.resolution.to_string(),
                    "Shared with the manual sky light; one shadow map for the current sun or moon.",
                ),
                (
                    Item::DirectionalRadius,
                    "Shadow coverage radius",
                    format!("{}k", s.graphics.lighting.directional.radius),
                    "Larger area trades nearby shadow detail for coverage.",
                ),
            ]
        }
        Page::PersistentEffects => vec![
            (
                Item::Dismemberment,
                if xbox {
                    "Enemy dismemberment"
                } else {
                    "Stealth Assassins dismemberment"
                },
                on(cuts.enabled),
                "Optional USA Rev 1 rules using Gaisen models: rear stealth kills / dive attacks can remove heads, ordinary deaths can remove a forearm. Includes final humanoid boss death replays and Kataoka's execution. Player and animal deaths are excluded. Changes gameplay RNG. Off by default.",
            ),
            (
                Item::SeverStealth,
                "Rear stealth kill: head",
                format!("{}%", cuts.stealth_head),
                "Chance at the original SA animation frame. Default 4%; other stealth-kill directions never sever limbs.",
            ),
            (
                Item::NativeStealthHead(0),
                "T2 Rikimaru left: head",
                format!("{}%", s.native_stealth_heads[0]),
                "Optional head removal at Rikimaru's native left execution neck-blood event. Requires dismemberment; 0% keeps the source outcome and RNG.",
            ),
            (
                Item::NativeStealthHead(1),
                "T2 Ayame falling: head",
                format!("{}%", s.native_stealth_heads[1]),
                "Optional head removal at Ayame's native falling execution neck-blood event. Requires dismemberment; 0% keeps the source outcome and RNG.",
            ),
            (
                Item::NativeStealthHead(2),
                "T2 Tatsumaru left: head",
                format!("{}%", s.native_stealth_heads[2]),
                "Optional head removal at Tatsumaru's native left execution neck-blood event. Requires dismemberment; 0% keeps the source outcome and RNG.",
            ),
            (
                Item::NativeStealthHead(3),
                "T2 Tatsumaru front: head",
                format!("{}%", s.native_stealth_heads[3]),
                "Optional head removal at Tatsumaru's native front execution punch impact. Keeps all source voices and sounds. Requires dismemberment; 0% keeps the source outcome and RNG.",
            ),
            (
                Item::NativeStealthHead(4),
                "T2 Tatsumaru right: head",
                format!("{}%", s.native_blade_heads[0]),
                "Optional head removal at this blade execution's authored neck-blood cue. Requires dismemberment; 0% preserves the source outcome and RNG. Independent of the rear-stealth chance.",
            ),
            (
                Item::NativeStealthHead(5),
                "T2 Rikimaru falling: head",
                format!("{}%", s.native_blade_heads[1]),
                "Optional head removal at this blade execution's authored neck-blood cue. Requires dismemberment; 0% preserves the source outcome and RNG. Independent of the rear-stealth chance.",
            ),
            (
                Item::NativeStealthHead(6),
                "T2 Rikimaru crouching: head",
                format!("{}%", s.native_blade_heads[2]),
                "Optional head removal at this blade execution's authored neck-blood cue. Requires dismemberment; 0% preserves the source outcome and RNG. Independent of the rear-stealth chance.",
            ),
            (
                Item::NativeStealthHead(7),
                "T2 Ayame front: head",
                format!("{}%", s.native_blade_heads[3]),
                "Optional head removal at this blade execution's authored neck-blood cue. Requires dismemberment; 0% preserves the source outcome and RNG. Independent of the rear-stealth chance.",
            ),
            (
                Item::NativeStealthHead(8),
                "T2 Ayame left: head",
                format!("{}%", s.native_blade_heads[4]),
                "Optional head removal at this blade execution's authored neck-blood cue. Requires dismemberment; 0% preserves the source outcome and RNG. Independent of the rear-stealth chance.",
            ),
            (
                Item::SeverDive,
                "Dive attack kill: head",
                format!("{}%", cuts.dive_head),
                "Default 4%. A failed head roll can still sever an arm.",
            ),
            (
                Item::SeverArms,
                "Ordinary kill: forearm",
                format!("{}%", cuts.arms),
                "Default 50%, after any unsuccessful dive-attack head roll. No arm roll during stealth kills.",
            ),
            (
                Item::SeverSide,
                "Right arm preference",
                format!("{}%", cuts.right_arm),
                "Conditional on severing an arm: default 50% chooses either side equally; 0 always left, 100 always right.",
            ),
            (
                Item::PlayerDismemberment,
                "Player dismemberment",
                on(cuts.player),
                "Allow the player to lose a head or forearm on a combat death. Separate from enemy SA rules; off by default. Does not change damage or cause death early.",
            ),
            (
                Item::PlayerSeverHead,
                if xbox {
                    "Player death · head"
                } else {
                    "Combat death: head (any enemy)"
                },
                format!("{}%", cuts.player_head),
                "Chance on ordinary combat death from any armed enemy, including halberd guards, before the arm roll. Disable Player dismemberment or set this to 0% to prevent it. Independent of Enemy execution decapitation; defaults to 4%.",
            ),
            (
                Item::PlayerSeverArms,
                "Player death: forearm",
                format!("{}%", cuts.player_arms),
                "Chance after a failed head roll. Default 50%; 100 always removes an arm when the head stays attached.",
            ),
            (
                Item::PlayerSeverSide,
                "Player right arm preference",
                format!("{}%", cuts.player_right_arm),
                "Default 50% chooses either arm equally; 0 always left, 100 always right.",
            ),
            (
                Item::HeadRest,
                "Severed head resting pose",
                cuts.head_rest.name().into(),
                "After landing: face up, either side, a mixture of those three, or the original tumble orientation. Both player and enemies; leaves severing chances and gameplay RNG alone. Applies to the next landing.",
            ),
            (
                Item::SaExecutionScene,
                "Uncensored execution scenes",
                on(cuts.execution_scene),
                "Restore Stealth Assassins' Rikimaru/Kataoka execution in T1 Mission 5 with Gaisen dialogue and audio. In native T2, use the connected European disc's complete Kagami/Toda execution, including English audio and original scene timing; without that disc the Japanese scene remains. Enable before the scene starts; off by default and independent of severing chances.",
            ),
            (
                Item::SeveredStyle,
                "Severed blood style",
                s.graphics.blood.severed_style.label().into(),
                "Both ends of the cut use the regular death burst. Choose Original, smoothed Original HD or Modern. Off hides these extra bursts. Use Ground blood spots to choose how they land.",
            ),
            (
                Item::SeveredBlood,
                "Severed wound bleeding",
                format!("{}%", s.graphics.blood.severed),
                "Sets the amount of blood from the body wound and detached part. 0 disables the effect. T1 includes rotating blood stars. Ground spots follow your retention and surface settings.",
            ),
            (
                Item::SeveredSeconds,
                "Severed wound duration",
                format!("{} s", s.graphics.blood.severed_seconds),
                "How long the detached part and body wound bleed after severing. Default 3 seconds; 0 stops extra bleeding.",
            ),
            (
                Item::BloodPreset,
                "Blood preset",
                s.graphics
                    .blood
                    .preset()
                    .map_or("Custom", |i| ["Original", "Modern", "Exaggerated"][i])
                    .into(),
                "Apply Original, Modern or Exaggerated blood in T1 and T2. Exaggerated uses large permanent pools, strong wound jets and 15-second death gushes; fine-tune below. Changes blood presentation only, including resetting its individual controls. Dismemberment and gameplay settings are separate.",
            ),
            (
                Item::BloodHit,
                "Blood spurts on hit",
                s.graphics.blood.hit.label().into(),
                "Off, Original, smoother Original HD, or soft Modern droplets. Modern T1 hits retain the textured impact burst at the spray's origin. Original HD keeps the retail spatter shapes, colors and timing; gameplay stays unchanged.",
            ),
            (
                Item::BloodDrips,
                "Wound drips",
                s.graphics.blood.drips.label().into(),
                "Extra bleeding after damage: Off, original square particles, rounded Original HD drops, or soft Modern droplets. Duration is adjustable below.",
            ),
            (
                Item::BloodDeath,
                "Death pool / star",
                s.graphics.blood.death.label().into(),
                "Off, Original, Original HD with smoother retail patterns, or a Modern pool. Appears after death and landing. Changing style clears existing death pools only.",
            ),
            if runtime == super::runtime::Runtime::Kurenai {
                (
                    Item::KurenaiPlayerPools,
                    "Death pools beneath heroes",
                    on(s.graphics.blood.kurenai_player_pools),
                    "Show the original four-part pools beneath either fallen hero using the selected style. Turn off to hide them. Enemy pools and hit spray are independent.",
                )
            } else {
                (
                    Item::BloodPlayerDeath,
                    "Death pool beneath player",
                    on(s.graphics.blood.player_death),
                    "Apply the selected death pool style to the player too. Retail only has enemy pools.",
                )
            },
            (
                Item::BloodDeathSize,
                "Death pool size",
                format!("{}%", s.graphics.blood.death_size),
                "Scale original death stars and modern pools beneath players and enemies, independently of wound drips and ground spots. Existing cosmetic pools regrow at the new size.",
            ),
            (
                Item::BloodGround,
                "Ground blood spots",
                s.graphics.blood.ground.label().into(),
                "Off, Original, smoother Original HD artwork, or Modern surface stains. Retain either original style below; Modern spots persist. Changing style clears existing spots only.",
            ),
            (
                Item::BloodRetain,
                "Retain original blood",
                on(s.graphics.blood.retain_original),
                "Keep Original / Original HD ground splats and death pools until the stain limit is reached. T2 also gains pools after completed stealth kills. Pools stay where the body settled when it is moved. Ground style is independent of hit spurts.",
            ),
            (
                Item::BloodConform,
                "Retained original blood follows surfaces",
                on(s.graphics.blood.conform_retained),
                "Lay retained Original / Original HD splats onto the floor and slopes instead of leaving camera-facing sprites floating in space. Preserves pixel artwork and size. Off keeps retail sprite placement. Changing clears existing ground splats.",
            ),
            (
                Item::BloodFadeSeconds,
                "Temporary blood fade",
                if s.graphics.blood.fade_seconds == 0 {
                    "Source timing".into()
                } else {
                    format!("{} s", s.graphics.blood.fade_seconds)
                },
                "Original / Original HD surface splats fade over 1–60 seconds from the authored fade onset; death pools fade after growing. No extra hold. Airborne droplets and water keep source timing. Retain original blood overrides this; Modern stains stay permanent. Logic ticks drive expiry, including pause and fast-forward. Changing clears affected stains.",
            ),
            (
                Item::BloodWaterSeconds,
                "Blood diffusion in water",
                if s.graphics.blood.water_seconds == 0 {
                    "Source effect".into()
                } else {
                    format!("{} s", s.graphics.blood.water_seconds)
                },
                "Replace blood landing in water with a local spreading, swirling cloud that completely dissolves in 1–30 seconds. Shorter is faster. Retention never makes it permanent. Dry stains keep their own timers. Changing duration clears clouds; enabling/disabling also clears existing ground stains.",
            ),
            (
                Item::BloodWaterFlow,
                "Blood drift with water",
                format!("{}%", s.graphics.blood.water_flow),
                "Drift water blood along authored texture motion where available. This is a bounded visual current cue, not a physical river simulation. 0% disables drift; clouds still spread and dissolve. No direction is invented for still water.",
            ),
            (
                Item::BloodModels,
                "Stain wounded models",
                on(s.graphics.blood.model_stains),
                "Retain soft wound stains on bodies independently of spray, drips and ground spots.",
            ),
            (
                Item::BloodWeapons,
                "Blood on weapons",
                on(s.graphics.blood.weapons),
                "Successful melee hits and stealth kills stain metal on player and enemy weapons. Small drips gradually remove wet blood; swinging sheds more. Dry traces remain until Clear blood or mission change. Cosmetic only.",
            ),
            (
                Item::WeaponBloodMetalOnly,
                "Weapon blood on metal only",
                on(s.graphics.blood.weapon_metal_only),
                "Restrict coating to silver-colored faces when available. Off stains the whole striking weapon, including colored blades and handles. Scabbards never receive weapon-hit blood.",
            ),
            (
                Item::WeaponBloodCoverage,
                "Weapon blood coverage",
                format!("{}%", s.graphics.blood.weapon_coverage),
                "Make coatings more visible without changing body/ground blood. 100% keeps the previous coverage. Requires Blood on weapons; 0 hides the coating.",
            ),
            (
                Item::WeaponBloodFlow,
                "Wet weapon blood flow",
                format!("{}%", s.graphics.blood.weapon_flow),
                "Gravity moves wet streaks across the blade and droplets fall from its lowest edge. Higher values flow and drip faster. Swings still shed blood; drying stops the flow. 0 keeps the previous static coating and tip drips.",
            ),
            (
                Item::WeaponReflections,
                "Metal weapon reflections",
                format!("{}%", s.graphics.weapon_reflections),
                "0 disables. Metal reflects the changing sky and nearby lights as the camera/blade moves, with shadow-aware highlights. Wood and cloth stay matte. This does not render mirror images of nearby objects.",
            ),
            (
                Item::BloodAmount,
                "Blood amount",
                format!("{}%", s.graphics.blood.amount),
                "Size of persistent stains and frequency of wound drips; does not affect damage or the original effect lifetime.",
            ),
            (
                Item::BloodyFootprints,
                "Bloody footprints",
                on(s.graphics.blood.footprints),
                "Walk through retained blood and carry it away on your soles in T1 and T2. Prints weaken over eight steps; they share the blood limit and Ground blood spots retention/fade. Enabled by Modern and Exaggerated blood presets.",
            ),
            (
                Item::CorpseSmears,
                "Corpse blood smears",
                on(s.graphics.blood.smears),
                "Moving settled corpses through retained blood leaves short smears on the floor. Works with native T2 dragging and optional T1 dragging. Presentation only; does not enable corpse dragging. Shares the blood limit and ground retention/fade.",
            ),
            (
                Item::BloodRunoff,
                "Blood runs down surfaces",
                on(s.graphics.blood.runoff),
                "Let retained blood trickle down walls and slopes. Original and Original HD need Retain original blood enabled. Turning off stops new trails without clearing stains.",
            ),
            (
                Item::BloodSeconds,
                "Wound bleeding",
                format!("{} s", s.graphics.blood.seconds),
                "How long each wound drips or spurts (default 3 seconds). Changes also affect active wounds; 0 stops extra bleeding. Retained stains and death pools remain.",
            ),
            (
                Item::BloodSpurts,
                "Wound spurt strength",
                format!("{}%", s.graphics.blood.spurts),
                "0 keeps drips only. Add pulsing jets from animated wounds using the selected Wound drips style. Strength and frequency weaken over the Wound bleeding duration. Cosmetic only; no health loss.",
            ),
            (
                Item::GushStyle,
                "Death gush style",
                s.graphics.blood.gush_style.label().into(),
                "Choose Original, Original HD or Modern for the optional upward death bursts. Off disables the extra gush without changing the death pool or ground spots.",
            ),
            (
                Item::DeathGush,
                "Death gush strength",
                format!("{}%", s.graphics.blood.death_gush),
                "Optional Onikage-inspired upward bursts using Death gush style. Starts with the original death blood and follows the body. Death pools must not be Off; Player death pool also controls the player. Cinematics and gameplay stay unchanged.",
            ),
            (
                Item::GushSeconds,
                "Death gush duration",
                format!("{} s", s.graphics.blood.gush_seconds),
                "How long a death gush lasts, with weakening pressure. Independent of wound bleeding; 0 stops it. Clear blood also stops active gushes.",
            ),
            (
                Item::BloodMarks,
                "Retained stain limit",
                if s.graphics.blood.marks == 0 {
                    "Unlimited".into()
                } else {
                    s.graphics.blood.marks.to_string()
                },
                "Maximum retained stains. 0 / Unlimited removes the count limit; the memory budget still applies. Type a value for an exact limit. Original / Original HD also need Retain original blood enabled.",
            ),
            (
                Item::BloodMemory,
                "Blood memory budget",
                if s.graphics.blood.memory_mib == 0 {
                    "Unlimited".into()
                } else {
                    format!("{} MiB", s.graphics.blood.memory_mib)
                },
                "Budget for retained blood geometry. Oldest stains are removed when full. 0 / Unlimited disables budget eviction; memory grows as blood accumulates. Type a value above the slider range if needed. GPU copies, rendering caches and rewind history use additional memory.",
            ),
            (
                Item::ClearBlood,
                "Clear blood",
                "Clear".into(),
                "Remove cosmetic stains and stop current bleeding without changing health.",
            ),
        ],
        Page::PlayerModel if runtime == super::runtime::Runtime::Kurenai => {
            let choice = |items: &[(Option<u16>, &str)], selected| {
                items
                    .iter()
                    .find(|(id, _)| *id == selected)
                    .unwrap_or(&items[0])
                    .1
                    .to_owned()
            };
            let body = "Change the local player model. Moves, armor protection, disguises and story scenes follow the game. F8 shows the equipped outfit.";
            let voice = "Choose the voice for this hero’s actions on this device. Individual sound replacements take priority. Dialogue and narration are unchanged.";
            let weapon = "Change or hide drawn blades on this device. Ayame uses the same model in both hands. Reach, damage and trails follow the equipped weapon. F8 restores its appearance.";
            vec![
                (
                    Item::KurenaiBody(0),
                    "Rin model",
                    choice(&KURENAI_BODIES, s.kurenai_bodies[0]),
                    body,
                ),
                (
                    Item::KurenaiBody(1),
                    "Ayame model",
                    choice(&KURENAI_BODIES, s.kurenai_bodies[1]),
                    body,
                ),
                (
                    Item::RfdMoveset(0),
                    "Rin moveset",
                    s.kurenai_styles[0].clone(),
                    BORROWED_MOVES,
                ),
                (
                    Item::RfdMoveset(1),
                    "Ayame moveset",
                    s.kurenai_styles[1].clone(),
                    BORROWED_MOVES,
                ),
                (
                    Item::KurenaiWeapon(0),
                    "Rin weapon",
                    choice(&KURENAI_WEAPONS, s.kurenai_weapons[0]),
                    weapon,
                ),
                (
                    Item::KurenaiWeapon(1),
                    "Ayame weapons",
                    choice(&KURENAI_WEAPONS, s.kurenai_weapons[1]),
                    weapon,
                ),
                (
                    Item::KurenaiVoice(0),
                    "Rin voice",
                    KURENAI_VOICES[s.kurenai_voices[0] as usize].into(),
                    voice,
                ),
                (
                    Item::KurenaiVoice(1),
                    "Ayame voice",
                    KURENAI_VOICES[s.kurenai_voices[1] as usize].into(),
                    voice,
                ),
            ]
        }
        Page::PlayerModel if xbox => {
            let body = "Choose a body from a connected disc. The change appears on the next game tick. Moves, weapons and hit detection stay with the player. Retro shows the original body.";
            let moveset = "Applies on the next mission load. Versus fighters use their own moves and equipment. Some lack hero actions. Imported styles use source poses and melee power with RFD movement, hit windows and combos. F8 keeps the moveset.";
            let weapon = "Choose a weapon model from your disc or hide the weapon. Both hands use the selected model. Reach, damage, timing and effects follow the original weapon. Retro shows the original equipment.";
            let voice = "Play another character’s voice cues in the current voice language. Missing cues keep the original sound. Individual sound replacements take priority. Narration and cutscenes are unchanged.";
            vec![
                (
                    Item::RfdMoveset(0),
                    "Player 1 moveset",
                    s.rfd_style(0).into(),
                    moveset,
                ),
                (
                    Item::RfdBody(0),
                    "Player 1 body",
                    s.rfd_bodies[0].clone(),
                    body,
                ),
                (
                    Item::RfdWeapon(0),
                    "Player 1 weapon",
                    tenchu_assets::darkness::characters::weapon_label(s.rfd_weapons[0]),
                    weapon,
                ),
                (
                    Item::RfdVoice(0),
                    "Player 1 voice",
                    rfd_voice(s.rfd_voices[0]),
                    voice,
                ),
                (
                    Item::RfdMoveset(1),
                    "Player 2 moveset",
                    s.rfd_style(1).into(),
                    moveset,
                ),
                (
                    Item::RfdBody(1),
                    "Player 2 body",
                    s.rfd_bodies[1].clone(),
                    body,
                ),
                (
                    Item::RfdWeapon(1),
                    "Player 2 weapon",
                    tenchu_assets::darkness::characters::weapon_label(s.rfd_weapons[1]),
                    weapon,
                ),
                (
                    Item::RfdVoice(1),
                    "Player 2 voice",
                    rfd_voice(s.rfd_voices[1]),
                    voice,
                ),
                (
                    Item::RfdExtraVoices,
                    "Extra fighter and boss voices",
                    on(s.rfd_extra_voices),
                    "Use voice lines from other stages on your RFD disc for guest fighters and custom wave opponents. Off keeps the stage’s own voices and all weapon sounds. Applies to your audio only.",
                ),
                (
                    Item::RfdDeathChance,
                    "Alternate player deaths",
                    format!("{}%", s.rfd_death_chance),
                    "Chance to show a different standing death animation from your RFD disc on the next fatal combat hit. Both local players use this setting. Grounded deaths, executions and dismemberment keep their own poses. Timing and damage stay unchanged. Retro shows the original pose.",
                ),
            ]
        }
        Page::PlayerModel => vec![
            (
                Item::KagamiCape,
                "Hide Kagami's cape",
                on(s.graphics.models.hide_kagami_cape),
                "Hide Lady Kagami's cape, including its upper attachments. Applies to her original JP/EU model in both engines and the model gallery. Visual only; off by default.",
            ),
            (
                Item::KagamiShoulders,
                "Hide Kagami's collar and shoulder pads",
                on(s.graphics.models.hide_kagami_shoulders),
                "Hide Lady Kagami's raised collar and shoulder armor while retaining her neck and arms. Independent of the cape. Custom replacement meshes are unchanged. Visual only; off by default.",
            ),
            (
                Item::StowUnarmedKills,
                "Stow blades for unarmed kills",
                on(s.graphics.models.stow_unarmed_kills),
                "Keep blades in their scabbards during T1 Rikimaru's bone break and Ayame's leg lock. In imported and native T2 pairs, covers Ayame's leg throw and Rikimaru's full bone-breaking counter against a drawing enemy. Visual only; timing, damage and weapon state are unchanged. Off by default.",
            ),
            (
                Item::RikimaruSheath,
                "Tenchu 2 Rikimaru sheath",
                on(s.graphics.models.rikimaru_sheath),
                "Replace T1 Rikimaru's built-in sheath with the one from an imported Tenchu 2 JP or EU disc (F6). Keeps the T1 sword, animations and combat. Supports his original and armoured bodies; other bodies and custom models are retained. Off, or no imported T2 disc, uses the original sheath. Visual only; off by default.",
            ),
            (
                Item::AlternateDeathChance,
                "Alternate player deaths",
                format!("{}%", s.alternate_death_chance),
                "Chance of an alternate pose on your next ordinary death. Uses regular combat deaths from humanoid players, guards, ninja, kunoichi and civilians. Excludes animals, special bosses and stealth-kill victims. Blood follows the chosen pose. 0% keeps retail. Visual only; failure timing and RNG are unchanged.",
            ),
            (
                Item::DeathSource,
                "Death animation source",
                s.death_source.name().into(),
                "Choose Tenchu 1, Tenchu 2 or both. Check individual clips under Choose and preview death animations. T2 requires an imported disc (F6). The chosen animation continues through cutscenes and holds its final pose.",
            ),
            (
                Item::PlayerModel,
                "Player body",
                s.player_model.clone(),
                "Appearance only; weapons, animation and gameplay remain unchanged.",
            ),
            (
                Item::ModelMoveset,
                "Override moveset",
                on(s.model_moveset),
                "Use the selected moveset's animations, attacks and weapons, independently of your body. Missing actions fall back to your protagonist. Turn off to restore player moves.",
            ),
            (
                Item::MovesetModel,
                "Moveset source",
                s.moveset_model.clone(),
                "Choose a saved mix or an available actor's moves while keeping your current body. T1 and supported T2 heroes/guards/bosses provide locomotion and melee combos. Connect Return from Darkness (Xbox) or Wrath of Heaven (USA PS2) in F6 for Rikimaru, Ayame and Tesshu styles, with source melee timing and host equipment. Paired grapples, skill specials and executions are not imported. Paired kills stay with the protagonist unless Import T2 stealth kills is enabled in T1. Items, unmapped actions, T2 scripted/projectile attacks and custom-body moves are not imported.",
            ),
            (
                Item::CombatStyle(0),
                "Combat style slot 1",
                s.combat_styles[0]
                    .as_deref()
                    .unwrap_or(super::styles::UNUSED)
                    .into(),
                super::styles::HELP,
            ),
            (
                Item::CombatStyle(1),
                "Combat style slot 2",
                s.combat_styles[1]
                    .as_deref()
                    .unwrap_or(super::styles::UNUSED)
                    .into(),
                super::styles::HELP,
            ),
            (
                Item::CombatStyle(2),
                "Combat style slot 3",
                s.combat_styles[2]
                    .as_deref()
                    .unwrap_or(super::styles::UNUSED)
                    .into(),
                super::styles::HELP,
            ),
            (
                Item::WeaponModel,
                "Weapon equipment",
                s.weapon_model.clone(),
                "Choose another character's weapons and weapon sounds independently of body, moveset and voice. In T1, custom sound rules for the campaign hero's weapon cues also apply to imported T2 equipment, with action-specific rules taking priority. Includes held, stowed and sheath models. Animations, attack reach and damage follow the moveset; select a matching single/dual-sword moveset for matching attacks. Follow moveset restores its equipment.",
            ),
            (
                Item::VoiceModel,
                "Player voice",
                s.voice_model.clone(),
                "Choose gameplay attack, injury and other vocal cues independently of body, weapons and moveset. T1 voices offer English, French, Italian and Japanese; Game language follows T1 dialogue settings (Japanese in native T2). Follow moveset restores its voice. Cutscene dialogue keeps the original recording.",
            ),
            (
                Item::ModelStealthKills,
                "Import T2 stealth kills",
                on(s.model_stealth_kills),
                "In T1, use the matching T2 hero’s paired kills with any body and normal moves. A selected T2 hero moveset takes priority. Connect a T2 disc in F6. Without it, T1 kills still work. Choose a pair under Movement → Stealth-kill animation. Off by default. Change after an execution finishes.",
            ),
            (
                Item::MixStealthKills,
                "Keep T1 stealth kills too",
                on(s.mix_stealth_kills),
                "With Import T2 stealth kills enabled, choose the T1 or T2 pair with equal probability at each eligible kill. Both use the existing directional selection. Without an imported pair, T1 remains available. Off keeps the previous T2-only selection; saves and rewind retain the choice.",
            ),
            (
                Item::ModelPlayerMovement,
                "Use player movement",
                on(s.model_moveset_options.player_movement),
                "With a moveset override enabled, use the mission protagonist's walking, running, dashes, crouching, jumping and climbing motions and speeds. Keep the selected actor's attacks.",
            ),
            (
                Item::ModelNoIdleTaunts,
                "Disable idle taunts",
                on(s.model_moveset_options.no_idle_taunts),
                "With a moveset override enabled, prevent the player's random idle fidgets and combat taunts from locking movement. Enemies and scripted actions are unchanged.",
            ),
            (
                Item::ReloadModels,
                "Load / reload folder",
                "Apply".into(),
                "Load pack.json from the folder above. Failed reloads keep the previous models.",
            ),
        ],
        Page::ImageEffects => {
            let post = &s.graphics.post;
            vec![
                (
                    Item::Post,
                    "Image effects",
                    on(post.enabled),
                    "Master switch; HUD remains unchanged.",
                ),
                (
                    Item::Bloom,
                    "Highlight bloom",
                    format!("{}%", post.bloom),
                    "Soft glow around bright surfaces and flames.",
                ),
                (
                    Item::BloomThreshold,
                    "Bloom threshold",
                    format!("{}%", post.bloom_threshold),
                    "Higher values restrict glow to brighter areas.",
                ),
                (
                    Item::Occlusion,
                    "Contact shading",
                    format!("{}%", post.occlusion),
                    "Nearby visible surfaces darken corners.",
                ),
                (
                    Item::OcclusionRadius,
                    "Contact shading radius",
                    format!("{}", post.occlusion_radius * 100),
                    "World units; larger values shade wider corners.",
                ),
                (
                    Item::Filmic,
                    "Filmic tone curve",
                    on(post.filmic),
                    "Roll off bright highlights; deepen dark tones.",
                ),
                (
                    Item::Contrast,
                    "Contrast",
                    format!("{}%", post.contrast),
                    "Contrast around middle gray.",
                ),
                (
                    Item::Saturation,
                    "Saturation",
                    format!("{}%", post.saturation),
                    "0 is monochrome; 100 is neutral.",
                ),
                (
                    Item::Temperature,
                    "Warm / cool balance",
                    post.temperature.to_string(),
                    "Negative cools; positive warms the image.",
                ),
                (
                    Item::Gamma,
                    "Shadow brightness",
                    format!("{}%", post.gamma),
                    "Raise to reveal dark details.",
                ),
                (
                    Item::Vignette,
                    "Vignette",
                    format!("{}%", post.vignette),
                    "Darken image edges; 0 disables.",
                ),
                (
                    Item::Sharpen,
                    "Sharpen",
                    format!("{}%", post.sharpen),
                    "Gentle local contrast; avoid high values.",
                ),
            ]
        }
        Page::Sky => {
            let sun = &s.graphics.lighting.directional;
            vec![
                (
                    Item::Lighting,
                    "Dynamic lighting",
                    on(s.graphics.lighting.enabled),
                    "Master switch for ambient, lamps and sky light.",
                ),
                (
                    Item::DirectionalIntensity,
                    "Sun / moon strength",
                    format!("{}%", sun.intensity),
                    "Requires Dynamic lighting; 0 disables sky light.",
                ),
                (
                    Item::DirectionalColor,
                    "Manual sun / moon color",
                    ["Neutral", "Cool moon", "Warm sun"][sun.color as usize].into(),
                    "Tint of the directional light.",
                ),
                (
                    Item::DirectionalAzimuth,
                    "Light compass angle",
                    format!("{} deg", sun.azimuth),
                    "Rotate the sky light around the scene.",
                ),
                (
                    Item::DirectionalElevation,
                    "Light elevation",
                    format!("{} deg", sun.elevation),
                    "Higher angles shorten shadows.",
                ),
                (
                    Item::DirectionalRadius,
                    "Shadow coverage radius",
                    format!("{}k", sun.radius),
                    "Larger area trades away nearby shadow detail.",
                ),
                (
                    Item::DirectionalResolution,
                    "Sky shadow resolution",
                    sun.resolution.to_string(),
                    "One map, independent of point-light quality.",
                ),
                (
                    Item::SkyTint,
                    "Cool ambient tint",
                    format!("{}%", s.graphics.lighting.sky_tint),
                    "Color retained baked shading toward blue.",
                ),
                (
                    Item::FogTint,
                    "Manual distance fog color",
                    ["Original black", "Night blue", "Warm dusk", "Gray mist"]
                        [s.graphics.post.fog_tint as usize]
                        .into(),
                    "Requires Image effects; retains fog distance.",
                ),
                (
                    Item::Haze,
                    "Atmospheric haze",
                    format!("{}%", s.graphics.post.haze),
                    "Image effects: extra gradual distance haze.",
                ),
            ]
        }
        Page::Assets => vec![
            (
                Item::SharpText,
                "High-definition text",
                on(s.sharp_text),
                "Sharp HUD with compact numbers, subtitles, menu labels and clearer disc-derived briefing calligraphy. English game language also translates T1 title/options labels.",
            ),
            (
                Item::AssetPack,
                "Replacement artwork",
                on(s.graphics.asset_pack),
                "Use the configured texture pack, including world, HUD and menu artwork.",
            ),
            (
                Item::ReloadAssets,
                "Reload asset pack",
                "Enter".into(),
                "Reload the configured pack; browsers use the site's cached export. Retain the last good pack on errors.",
            ),
            (
                Item::Upscale,
                "Texture reconstruction",
                match s.graphics.upscale {
                    2 => "Scale2x",
                    4 => "Scale4x",
                    _ => "Original",
                }
                .into(),
                "Smooth pixel stair-steps; no new detail.",
            ),
            (
                Item::SmoothModels,
                "Smooth model lighting",
                on(s.graphics.smooth_models),
                "For dynamic lights; preserve sharp creases.",
            ),
            (
                Item::ModelDetail,
                "Character contours",
                ["Original", "Subtle", "Rounded"][s.graphics.model_detail as usize].into(),
                "Curve original actors; keep joints in place.",
            ),
        ],
        Page::General => vec![
            (
                Item::SubtitleLanguage,
                "Subtitle language",
                if xbox {
                    s.rfd_subtitles.label()
                } else {
                    match s.subtitle_language {
                        None => "Follow game language",
                        Some(tenchu_assets::script::Language::English) => "English",
                        Some(tenchu_assets::script::Language::French) => "French",
                        Some(tenchu_assets::script::Language::Italian) => "Italian",
                        Some(tenchu_assets::script::Language::Japanese) => "Japanese",
                    }
                }
                .into(),
                "Choose T1 cinematic subtitles independently of dialogue audio and scene/camera presentation, including movies and T1 scenes imported into T2. Follow game language preserves their original linked behavior. Native T2 training uses Japanese instructions by default; English uses instruction artwork from your connected European T2 disc, falling back to Japanese if unavailable. Training narration stays Japanese; other subtitle choices also use Japanese there. Native T2 cinematic subtitles remain Japanese-only.",
            ),
            (
                Item::MenuButtons,
                "Menu buttons",
                if xbox {
                    use super::MenuButtons;
                    match s.menu_buttons() {
                        MenuButtons::CrossCircle => "A / B",
                        MenuButtons::CircleCross => "B / A",
                        MenuButtons::CrossTriangle => "A / Y",
                    }
                    .into()
                } else {
                    let (confirm, back) = s.menu_buttons().names();
                    format!("{confirm} / {back}")
                },
                "Confirm / back: Cross / Circle, Circle / Cross, or Stealth Assassins-style Cross / Triangle. Physical controller positions and matching prompts; independent of gameplay remapping. Enter/Esc keep their keyboard actions.",
            ),
            #[cfg(not(target_arch = "wasm32"))]
            (
                Item::StartupGame,
                "Game at startup",
                if s.ask_which_game {
                    "Ask every time"
                } else {
                    "Last played"
                }
                .into(),
                "Choose which game menu opens when you start Tenchu Native. With several playable games, ask every time or reopen the last one you played. A single game opens directly. Opening a specific disc always takes priority.",
            ),
            (
                Item::Randomizer,
                "Randomizer (F7)",
                "Open…".into(),
                "Configure a separate seeded run with full-disc player/enemy pools, stages, HP and equipment.",
            ),
            gameplay(),
            (
                Item::Preset,
                "Graphics preset",
                super::presets::NAMES[s.graphics.preset() as usize].into(),
                "High, Ultra and Showcase enable the visual improvements together. Showcase emphasizes lighting and effects. Weather type and gameplay remain your choice.",
            ),
            (
                Item::Retro,
                "Retro comparison (F8)",
                on(s.retro),
                "Preview Original graphics, textures, fonts and models. Toggle back to your exact visual settings; gameplay settings stay unchanged.",
            ),
            (
                Item::Fps,
                "FPS and tick counter",
                on(s.show_fps),
                "Display frames/second and game tick.",
            ),
            (
                Item::Performance,
                "Performance charts",
                on(s.show_performance),
                "Live CPU/GPU stage times; remains visible during play.",
            ),
            (
                Item::Focus,
                "Pause on defocus",
                on(s.pause_on_defocus),
                "Off: game and audio keep running.",
            ),
            (
                Item::MenuPause,
                "Pause while settings are open",
                on(s.pause_in_menu),
                "Off: watch the game live while adjusting settings.",
            ),
            (
                Item::MusicWhilePaused,
                "Music while paused",
                on(s.music_while_paused),
                "Keep in-mission music playing during F3/F4, settings-menu and defocus pauses. Gameplay sounds stay paused; movies and narration still pause normally.",
            ),
            (
                Item::UsTitle,
                "US Stealth Assassins title screen",
                on(s.t1_menu.us_title),
                "Connect Stealth Assassins (USA) in F6 for the western title, seals and menu. The Mission editor stays available. A missing disc keeps the Gaisen title.",
            ),
            (
                Item::OpeningMovie,
                "Opening movie",
                s.t1_menu.opening.label().into(),
                "Play the intro from the selected disc at startup and after idling on the title screen. Match title screen follows the US title option. Connect the disc in F6 or Gaisen plays.",
            ),
            (
                Item::RnkCredits,
                "RNK illustrated ending",
                on(s.t1_menu.rnk_credits),
                "Connect Rittai Ninja Katsugeki in F6 for the original Japanese illustrated ending and credits after either hero’s epilogue. A missing disc keeps Gaisen.",
            ),
            (
                Item::MissionHints,
                "Pre-mission hints",
                match (
                    s.mission_hints,
                    s.t1_menu.rnk_hints && !cfg!(target_arch = "wasm32"),
                ) {
                    (false, _) => "Off",
                    (true, false) => "Shinobi Gaisen",
                    (true, true) => "RNK mission logos",
                }
                .into(),
                if cfg!(target_arch = "wasm32") {
                    "Show Gaisen’s original mission title and tips after equipment selection, including retries and Training. Press the menu confirm button, Enter or tap to continue."
                } else {
                    "Show the mission title and tips after equipment selection. Connect Rittai Ninja Katsugeki (Japan) in F6 for RNK’s painted logos. Missions 4 and 5 or a missing disc use Gaisen. Confirm or tap to continue."
                },
            ),
            (
                Item::RnkItems,
                "RNK item screen",
                on(s.t1_menu.rnk_items),
                "Connect Rittai Ninja Katsugeki (Japan) in F6 for its equipment room and shelves. Keeps Gaisen’s items, limits and help. Missing artwork uses Gaisen.",
            ),
            (
                Item::RnkOptions,
                "RNK options screen",
                on(s.t1_menu.rnk_options),
                "Connect Rittai Ninja Katsugeki (Japan) in F6 for the sunset and wooden menu signs in Options. All Gaisen settings stay available. Missing artwork uses Gaisen.",
            ),
            (
                Item::T2GameOver,
                "Tenchu 2 game over screen",
                on(s.t2_game_over),
                "Show the campaign hero’s failure artwork and play the original music on the next defeat. Turn off for a plain retry prompt.",
            ),
            (
                Item::WaitAfterDeath,
                "Wait after death",
                on(s.wait_after_death),
                "Hold the completed death scene until Enter, the menu confirm button or Start. Off: automatically show mission failure, as in retail.",
            ),
            (
                Item::LiveDeathScene,
                "Keep world running after death",
                on(s.live_death_scene),
                "Guards return to patrol and effects keep running after the campaign death animation. Also enables Wait after death. Off: freeze the final scene. Waiting longer does not change your retry seed.",
            ),
            (
                Item::ShopLighting,
                "Shop window and lighting",
                on(s.graphics.shop_lighting),
                "Show the configured sky, wind-driven rain/snow and the mission's original snowfall outside the window. Moving window-grid light and soft shadows relight the painted room. Off keeps the painting unchanged.",
            ),
            (
                Item::Fullscreen,
                "Fullscreen",
                on(s.fullscreen),
                "Borderless desktop fullscreen.",
            ),
            (
                Item::Vsync,
                "VSync",
                on(s.vsync),
                "Display pacing only; logic stays 30 Hz.",
            ),
            (
                Item::Hud,
                "Gameplay HUD",
                on(s.show_hud),
                "Show health, inventory and proximity.",
            ),
            (
                Item::TrialTimer,
                "Custom map timer",
                on(s.show_trial_timer),
                "Show the clock and time-adjustment notices in Mission editor challenges and custom maps. Hiding them keeps time limits, scoring and records running normally.",
            ),
            (
                Item::Volume,
                "Master volume",
                format!("{}%", s.volume),
                "Changes output volume; 0 is mute.",
            ),
            (
                Item::BurningSpatial,
                "Local burning-body sound",
                on(s.burning_sound.spatial),
                "Fade burning-body crackles with distance. Off restores the previous map-wide playback; lightning item casting remains global.",
            ),
            (
                Item::BurningVolume,
                "Burning-body volume",
                format!("{}%", s.burning_sound.volume),
                "Volume of crackles from burning actors, in addition to master/effects volume. 0 mutes them.",
            ),
            (
                Item::BurningRange,
                "Burning-body hearing range",
                s.burning_sound.range.to_string(),
                "World units; local burning sounds fade smoothly to silence at this distance (6000 by default).",
            ),
            (
                Item::EnglishShuriken,
                "English item name: Shuriken",
                on(s.english_shuriken),
                "Use Shuriken in English shop help to match the throwing-star icon. Off uses the disc's Crimson Blade title. Works with original and replacement artwork.",
            ),
            (
                Item::Reset,
                "Restore defaults",
                "Enter".into(),
                "Reset settings to the original experience.",
            ),
        ],
        Page::Graphics => vec![
            (
                Item::RecoverEyes,
                "Recover hurt eye expression",
                on(s.graphics.recover_eyes),
                "In Return from Darkness, reopen a living player's eyes after the hurt expression ends. Modern presets enable this. Original and Retro retain the Xbox expression; cutscenes and defeated players are unchanged.",
            ),
            (
                Item::HudArt,
                "T1 HUD artwork",
                s.graphics.hud_art.label().into(),
                "Choose Gaisen, Stealth Assassins Ki symbols or original Japanese RNK health bars and Ki symbols. Connect the matching retail disc in F6 → Connect another disc. Missing resources fall back to Gaisen. Uses the current game’s Ki detection and animation.",
            ),
            (
                Item::WallOverlap,
                "T1 wall overlap",
                on(s.graphics.wall_overlap),
                "Keep characters, weapons and original blob shadows visible where they meet a nearby wall, as on PS1. Off uses per-pixel depth alone. Collision and dynamic shadows are unchanged.",
            ),
            (
                Item::StealthCamera,
                "Cinematic stealth-kill camera",
                on(s.graphics.stealth_camera),
                "Smoothly pan into and out of T1 stealth-kill shots. Keeps the original shot selection, collision queries and gameplay timing. Included in Modern presets; Original keeps the source cuts.",
            ),
            (
                Item::HideCinematicBars,
                "Hide cinematic black bars",
                on(s.graphics.hide_cinematic_bars),
                "Remove the top and bottom letterbox overlays from in-engine T1 and T2 cutscenes. Keeps subtitles, fades, camera framing and gameplay timing. Does not crop movies or change the display aspect ratio. Off by default.",
            ),
            (
                Item::Retro,
                "Retro comparison (F8)",
                on(s.retro),
                "Preview Original graphics, textures, fonts and models. Toggle back to your exact visual settings; gameplay settings stay unchanged.",
            ),
            (
                Item::Preset,
                "Visual preset",
                super::presets::NAMES[s.graphics.preset() as usize].into(),
                "Graphics only; preserves artwork pack preference.",
            ),
            (
                Item::RenderResolution,
                "Rendering resolution",
                super::resolution_label(s.graphics.render_height),
                "Native follows the window. Choose a fixed height to change rendering cost or detail. Width follows the picture's aspect ratio. F1 stays at window resolution.",
            ),
            (
                Item::Fog,
                "Black distance fog",
                on(s.graphics.fog),
                "Visual only; AI and activation stay intact.",
            ),
            (
                Item::FogDistance,
                "Fog distance",
                format!("{}%", s.graphics.fog_distance),
                "Scale the original camera-depth fog curve.",
            ),
            (
                Item::DistantDoors,
                if runtime == super::runtime::Runtime::Kurenai {
                    "Distant scenery"
                } else {
                    "Distant scenery without fog"
                },
                on(s.graphics.distant_doors),
                "Show doors, training signs and other scenery beyond retail range when fog is disabled or extended. Collision and activation stay unchanged. Off restores retail drawing.",
            ),
            (
                Item::Textures,
                "Textures",
                on(s.graphics.textures),
                "Original textures or untextured geometry.",
            ),
            (
                Item::Shading,
                "Vertex shading",
                on(s.graphics.shading),
                "Toggle original baked vertex colors.",
            ),
            (
                Item::Exposure,
                "Exposure",
                format!("{}%", s.graphics.exposure),
                "Scene brightness; leaves UI unchanged.",
            ),
            (
                Item::Filtering,
                "Texture filtering",
                runtime.filters()[usize::from(s.graphics.filtering())].into(),
                "Mipmaps reduce shimmer; aniso keeps detail.",
            ),
            (
                Item::Magnification,
                "Close-up textures",
                ["Smooth", "Crisp", "Cubic", "Pixel"][usize::from(s.graphics.magnification)].into(),
                "With filtering: crisp edges, cubic curves, or original pixels; distant mipmaps stay on.",
            ),
            (
                Item::SurfaceDetail,
                "Surface depth",
                ["Off", "Bump", "Parallax"][usize::from(s.graphics.surface_detail)].into(),
                "Opaque scenery: inferred grain and seams respond to lights. Parallax adds view-dependent relief; no geometry changes.",
            ),
            (
                Item::SurfaceStrength,
                "Depth strength",
                format!("{}%", s.graphics.surface_strength),
                "Keep subtle: painted brightness is only a height estimate. Asset packs can supply height maps or disable individual materials.",
            ),
            (
                Item::Interpolation,
                "Smooth model motion",
                on(s.graphics.interpolation),
                "Visual poses and gameplay camera between 30 Hz ticks; adds up to one tick of display delay.",
            ),
            (
                Item::Antialiasing,
                "Edge anti-aliasing",
                sample_label(s.graphics.samples),
                "MSAA: only modes supported by this GPU.",
            ),
        ],
        Page::Overlays => vec![
            (
                Item::Hitboxes,
                "Body / attack hitboxes",
                on(d.hitboxes),
                "Cyan: body; amber: active attack slots.",
            ),
            (
                Item::Sight,
                "Enemy sight bounds",
                on(d.sight),
                "Calm-state sight bounds clipped by collision walls, floors and ceilings. No AI edits.",
            ),
            (
                Item::SightStance,
                "Sight target stance",
                ["Player", "Stand", "Sneak"][d.sight_stance as usize].into(),
                "Player follows current stance; no AI edits.",
            ),
            (
                Item::Collision,
                "Collision surfaces",
                on(d.collision),
                "ACM floor masks/slopes; not model bounds.",
            ),
            (
                Item::CollisionOnly,
                "Collision only",
                on(d.collision_only),
                "Hide scenery/models to inspect terrain.",
            ),
            (
                Item::Patrols,
                "Patrol paths",
                on(d.patrols),
                "Original routes, projected onto terrain.",
            ),
            (
                Item::Events,
                "Event regions",
                on(d.events),
                "Spatial ESD records, including inactive.",
            ),
            (
                Item::SoundTriggers,
                "Sound triggers",
                on(d.sound_triggers),
                "T2 instruction-sign regions, lesson targets and scenery sounds. Close F1 and click/tap a marker to preview its sound, also while paused or in free camera. Does not advance lessons or activate traps.",
            ),
            (
                Item::Labels,
                "Actor labels",
                on(d.labels),
                "Live IDs, types and HP; gray: suspended.",
            ),
            (
                Item::Xray,
                "X-ray overlays",
                on(d.xray),
                "Show inspection geometry through walls.",
            ),
            (
                Item::Trail,
                "Player trail",
                on(d.show_trail),
                "Last 1800 sampled updates; about 60 sec.",
            ),
        ],
        Page::Camera => vec![
            (
                Item::FreeCamera,
                "Free camera / F2",
                on(d.camera.is_some()),
                if cfg!(target_os = "android") {
                    "Move/Camera sticks fly/look. Rise, Descend and Boost change movement. Back returns to the player."
                } else {
                    "WASD/QE fly, RMB look; no player input."
                },
            ),
            (
                Item::FlightSpeed,
                "Flight speed",
                format!("{}k/s", d.flight_speed),
                "World units/sec; hold Shift for 4x speed.",
            ),
            (
                Item::Fov,
                "Camera field of view",
                format!("{:.0}", d.camera.map_or(44.0, |c| c.fov)),
                "Free camera only; original view unchanged.",
            ),
            (
                Item::FocusPlayer,
                "Focus player",
                "Enter".into(),
                "Move the inspection camera to the player.",
            ),
            (
                Item::FocusActor,
                "Focus selected actor",
                "Enter".into(),
                "Move to the selected actor without following.",
            ),
            (
                Item::Actor,
                "Selected actor",
                format!("#{}", d.selected_actor),
                "Choose the actor to focus or follow; changes the subject while following.",
            ),
            (
                Item::FollowActor,
                "Follow selected actor",
                on(d.camera_actor.is_some() || d.follow_camera.is_some()),
                "Orbit the selected actor with RMB/right stick, including after death. Player input stays enabled; F2 returns to the game camera.",
            ),
            (
                Item::FollowDistance,
                "Follow distance",
                s.navigation.distance.to_string(),
                "Orbit distance; walls shorten it. Sensitivity is shared with Movement settings.",
            ),
            (
                Item::Overhead,
                "Overhead view",
                "Enter".into(),
                "Look down over the selected actor.",
            ),
            (
                Item::SaveCamera,
                "Save camera bookmark",
                "Enter".into(),
                "One camera bookmark for this mission.",
            ),
            (
                Item::RestoreCamera,
                "Recall camera bookmark",
                "Enter".into(),
                "Restore position, heading and field of view.",
            ),
            (
                Item::PhotoMode,
                "Clean photo view / F10",
                on(d.photo_mode),
                "Hide HUD/helpers; F2 camera, F3 pause, F9 shot.",
            ),
        ],
        Page::Actor => vec![
            (
                Item::Actor,
                "Selected actor",
                format!("#{}", d.selected_actor),
                "Left/right selects; click actors in freecam.",
            ),
            (
                Item::InspectActor,
                "Actor state display",
                on(d.inspect_actor),
                "Position, HP, motion, flags and AI programs.",
            ),
            (
                Item::KillActor,
                "Kill selected actor",
                "Kill".into(),
                "GAMEPLAY EDIT: force the selected NPC's death, including bosses and invulnerable actors. Death animations and mission objectives continue normally. Unavailable during cutscenes or stealth kills. Ends input recording; no TRIAL records.",
            ),
            (
                Item::ClickKill,
                "Click to kill",
                on(d.click_kill),
                "Close F1 and click/tap an NPC's body hitbox to force its death. Works with the normal or free camera. Esc/Back cancels; resets on a new mission or area.",
            ),
            (
                Item::Target(0),
                "Teleport X",
                d.target[0].to_string(),
                "Enter: type exact value. Arrows: +/-100.",
            ),
            (
                Item::Target(1),
                "Teleport Y",
                d.target[1].to_string(),
                "Game coordinates: negative Y is upward.",
            ),
            (
                Item::Target(2),
                "Teleport Z",
                d.target[2].to_string(),
                "Enter: type exact value. Arrows: +/-100.",
            ),
            (
                Item::PlayerPosition,
                "Copy player position",
                "Enter".into(),
                "Set the destination to the player position.",
            ),
            (
                Item::CameraPosition,
                "Copy camera position",
                "Enter".into(),
                "Set destination to the free camera position.",
            ),
            (
                Item::SnapFloor,
                "Snap to collision floor",
                on(d.snap_to_floor),
                "Nearest floor below target, from 1000 above.",
            ),
            (
                Item::Teleport,
                "Teleport player",
                "Enter".into(),
                "GAMEPLAY EDIT: ends the current recording.",
            ),
            (
                Item::PickTeleport,
                "Pick teleport destination",
                "Enter".into(),
                "Close menu and click a collision surface.",
            ),
        ],
        Page::Simulation => vec![
            gameplay(),
            (
                Item::Pause,
                "Pause simulation / F3",
                on(paused),
                "F3 works with the menu open or closed.",
            ),
            (
                Item::Step,
                "Advance one tick / F4",
                "Enter".into(),
                "Run one 1/30s update, then remain paused.",
            ),
            (
                Item::Speed,
                "Simulation speed",
                if d.speed == 0 {
                    "Unlimited".into()
                } else {
                    format!("{}%", d.speed)
                },
                "Host pacing only; every logic tick still runs.",
            ),
            (
                Item::CutsceneSpeed,
                "Auto cutscene speed",
                if s.cutscene_speed == 0 {
                    "Max".into()
                } else {
                    format!("{}x", s.cutscene_speed)
                },
                "Hold Backspace for Max during cutscenes. Accelerated playback mutes audio, then resumes it at the matching position. Gameplay and menus stay at normal speed.",
            ),
            (
                Item::SightDistance,
                "Enemy sight distance",
                format!("{}%", d.sight_percent),
                "GAMEPLAY EDIT: sight ranges, not activation.",
            ),
            (
                Item::KeepEnemiesActive,
                "Keep all enemies active",
                on(if runtime == super::runtime::Runtime::Kurenai {
                    super::gameplay::kurenai_options(s, d).keep_active
                } else {
                    s.keep_enemies_active
                }),
                "GAMEPLAY EDIT: distant enemies keep thinking and patrolling. Each placed guard can call once per alert; recruits cannot call. Reinforcements need terrain cover. Ends recording.",
            ),
            (
                Item::IndependentAttacks,
                "Independent enemy attacks",
                on(match runtime {
                    super::runtime::Runtime::Darkness => s.rfd_independent_attacks,
                    super::runtime::Runtime::Kurenai => {
                        super::gameplay::kurenai_options(s, d).independent_attacks
                    }
                    _ => s.independent_attacks,
                }),
                "GAMEPLAY EDIT: each enemy uses its own attack cooldown instead of sharing a timer. More enemies can attack together; individual attack speed is unchanged. Ends recording.",
            ),
            (
                Item::FullEnemyMeleeDamage,
                "Full enemy melee damage",
                on(s.full_enemy_melee_damage),
                "Remove the original reduction to one-third damage when one NPC hits another with a melee weapon. Retains other source modifiers, blocking and damage reactions; does not copy player armor, sheathed penalties or detection bonuses to NPCs. Player attacks, projectiles and special damage are unchanged. Gameplay option; off by default; disables input recording and TRIAL records.",
            ),
            (
                Item::MultiTargetAttacks,
                "Multi-target player attacks",
                on(match runtime {
                    super::runtime::Runtime::Darkness => s.rfd_multi_target_attacks,
                    super::runtime::Runtime::Kurenai => {
                        super::gameplay::kurenai_options(s, d).multi_target
                    }
                    _ => s.multi_target_attacks,
                }),
                "New melee swings can hit several targets, once per target with each weapon hitbox. Keeps normal damage, blocking, weapon clashes and terrain checks. Items and enemy attacks are unchanged. Gameplay option; disables input recording and TRIAL records.",
            ),
            (
                Item::AttackAssist,
                "Forward melee assist",
                on(match runtime {
                    super::runtime::Runtime::Darkness => s.rfd_attack_assist,
                    super::runtime::Runtime::Kurenai => {
                        super::gameplay::kurenai_options(s, d).attack_assist
                    }
                    _ => s.attack_assist,
                }),
                "Prefer a nearby enemy in front with a clear terrain path, then retain it through a combo. Turns smoothly during the original wind-up only; no extra reach, damage or hit time. Stealth kills, ranged attacks and backward attacks stay original. Gameplay option; off by default.",
            ),
            (
                Item::StrictCorpseSight,
                "Strict corpse visibility",
                on(if runtime == super::runtime::Runtime::Darkness {
                    s.rfd_strict_corpse_sight
                } else if runtime == super::runtime::Runtime::Kurenai {
                    super::gameplay::kurenai_options(s, d).strict_corpse_sight
                } else {
                    s.strict_corpse_sight
                }),
                "Require clear terrain sight from a guard's eyes to the body's animated position before discovering it. Prevents the original feet-to-air ray from seeing bodies behind cover. Visible bodies still raise shared alerts. Gameplay option; off by default.",
            ),
            (
                Item::QuickShurikenDodge,
                "Quick shuriken evasion",
                on(if runtime == super::runtime::Runtime::Darkness {
                    s.rfd_quick_shuriken_dodge
                } else if runtime == super::runtime::Runtime::Kurenai {
                    super::gameplay::kurenai_options(s, d).quick_shuriken_dodge
                } else {
                    s.quick_shuriken_dodge
                }),
                "Alert armed enemies immediately sidestep when you aim shuriken at them, at most once a second. Requires clear sight and their own dodge motion; attacks, injuries and scripted scenes are not interrupted. Changes gameplay; off by default.",
            ),
            (
                Item::DetectionDamage,
                "Damage per repeat detection",
                if escalation.increment == 0 {
                    "Off".into()
                } else {
                    format!("+{}%", escalation.increment)
                },
                "GAMEPLAY EDIT: first sighting does normal damage. Each time this guard sees you again after fully calming down, increase its damage to you. Shared alarms and brief sight loss do not count. Turning off or starting a mission resets encounters. Disables input recording and TRIAL records.",
            ),
            (
                Item::DetectionDamageLimit,
                "Maximum detection damage bonus",
                format!("+{}%", escalation.maximum),
                "Cap the extra health damage from repeat detections. +100% doubles damage; 0 disables escalation. Attack speed, knockback and hit reactions stay unchanged.",
            ),
            (
                Item::ReinforcementsPerCall,
                "Guards per reinforcement call",
                call.count.to_string(),
                "For all-active mode or behavior profiles: each placed guard can call up to this many guards once per alert, limited by nearby clear, covered ground and population capacity. Resets after returning to calm with no alert. Recruits never call. 0 disables extra guards; civilian replacements still work. Ends recording.",
            ),
            (
                Item::RandomReinforcements,
                "Random reinforcement count",
                on(call.random),
                "All-active mode only: randomly choose 1 through Guards per reinforcement call, instead of a fixed count. 0 still disables extra guards. Ends recording.",
            ),
            (
                Item::WitnessedKillReinforcements,
                "Call aid after witnessed kills",
                on(call.witnessed_kills),
                "All-active mode only: the nearest guard who sees a non-stealth guard kill retreats to seek reinforcements. Requires range, facing and terrain line of sight; respects call counts and population limits. Recruits never call. Off by default.",
            ),
            (
                Item::ReinforcementLimit,
                "Reinforcement population limit",
                if limit == 0 {
                    "Unlimited".into()
                } else {
                    limit.to_string()
                },
                "All-active mode only: stop calling extra guards at this total actor count, including the player and corpses. 0 = Unlimited. Existing actors and civilian replacements are kept. Ends recording.",
            ),
            (
                Item::RewindHistory,
                "Rewind history (seconds)",
                s.rewind_seconds.to_string(),
                "0 disables capture. Keep every game update for up to 30 seconds; 96 MiB maximum. Heavy effects can shorten the history. Cleared on retry, mission change or loading a file.",
            ),
            (
                Item::RewindSpeed,
                "Rewind speed (%)",
                s.rewind_speed.to_string(),
                "Backward playback speed: 100 = real time, 200 = twice as fast. No forward simulation runs during rewind. Audio resumes from the restored point.",
            ),
            (
                Item::Rewind,
                "Rewind / Ctrl+F12",
                "Rewind".into(),
                "Play backward, then use the timeline to seek either way. Ctrl+F12 stops; F3 resumes here and discards only the recorded future. Restores gameplay and effects; ends input recording and disables TRIAL records.",
            ),
            (
                Item::StateSlot,
                "Savestate slot",
                (d.state_slot + 1).to_string(),
                "Five separate mid-mission slots. F11 saves; F12 loads. Same game version required.",
            ),
            (
                Item::SaveState,
                "Save state / F11",
                "Save".into(),
                "Replace the selected slot. Includes RNG, enemies, items, effects and blood; does not change campaign progress saves.",
            ),
            (
                Item::LoadState,
                "Load state / F12",
                "Load".into(),
                "Restores gameplay and pauses. F3 resumes. Ends input recording; disables TRIAL records. Keeps current graphics preferences.",
            ),
            (
                Item::Screenshot,
                "Screenshot / F9",
                "Enter".into(),
                "Save the current view under screenshots/.",
            ),
            (
                Item::ResetTweaks,
                "Reset simulation tweaks",
                "Enter".into(),
                "Restore original speed, enemy sight, activation and attack coordination.",
            ),
        ],
        Page::Lighting => {
            let light = &s.graphics.lighting;
            let position = d.light.unwrap_or_default().to_array();
            vec![
                (
                    Item::Lighting,
                    "Dynamic lighting",
                    on(light.enabled),
                    "Master switch: light sources plus ambient.",
                ),
                (
                    Item::Shadows,
                    "Model / weapon shadows",
                    on(light.shadows),
                    "Real geometry blocks each enabled light.",
                ),
                (
                    Item::ShadowPreview,
                    if runtime == super::runtime::Runtime::Kurenai
                        && d.kurenai.shadow_preview.is_some()
                    {
                        "End shadow preview"
                    } else {
                        "Preview model shadows"
                    },
                    "Enter".into(),
                    "Lit player, dark ambient, blob shadows off.",
                ),
                (
                    if xbox {
                        Item::RfdStencilShadows
                    } else {
                        Item::BlobShadows
                    },
                    if xbox {
                        "Xbox stencil shadows"
                    } else {
                        "Original blob shadows"
                    },
                    on(if xbox {
                        s.graphics.rfd_stencil_shadows
                    } else {
                        s.graphics.blob_shadows
                    }),
                    if xbox {
                        "Original actor shadows, directed downward and away from nearby lights. Independent of modern cast shadows."
                    } else {
                        "Original ground decals; separate from models."
                    },
                ),
                (
                    Item::FireLights,
                    "Fire / explosion lights",
                    on(light.fires),
                    "Fires, burning characters, grenades, embers and kaen flames illuminate nearby surfaces. Transient lights share the light and shadow budgets.",
                ),
                (
                    Item::LightCount,
                    "Lights per region",
                    light.count.to_string(),
                    "0-16 overlapping lights per world region. Distant visible lamps stay lit independently of player/camera distance. Shadows have a separate budget and cost extra.",
                ),
                (
                    Item::LightRadius,
                    "Light radius",
                    if runtime == super::runtime::Runtime::Kurenai {
                        format!("{} m", light.radius)
                    } else {
                        format!("{}k", light.radius)
                    },
                    "World units; larger radius softens falloff.",
                ),
                (
                    Item::LightIntensity,
                    "Light intensity",
                    format!("{}%", light.intensity),
                    "Strength of added point lighting.",
                ),
                (
                    Item::LightAmbient,
                    "Ambient brightness",
                    format!("{}%", light.ambient),
                    "Retained baked light in shadowed areas.",
                ),
                (
                    Item::LightResolution,
                    "Shadow resolution",
                    light.resolution.to_string(),
                    "Per face: 256-2048. Higher uses more GPU.",
                ),
                (
                    Item::DebugLight,
                    "Movable light",
                    on(d.light.is_some()),
                    "Session-only light; no gameplay effects.",
                ),
                (
                    Item::PlaceLight,
                    "Place light at camera",
                    "Enter".into(),
                    "Freeze a light at the current view position.",
                ),
                (
                    Item::PlayerLight,
                    "Place light above player",
                    "Enter".into(),
                    "Place above/beside player to inspect shadows.",
                ),
                (
                    Item::FollowLight,
                    "Light follows camera",
                    on(d.light_follow),
                    "Move with free camera to inspect occlusion.",
                ),
                (
                    Item::LightAxis(0),
                    "Light X",
                    format!("{:.0}", position[0]),
                    "Arrows move fixed light by 500 world units.",
                ),
                (
                    Item::LightAxis(1),
                    "Light Y",
                    format!("{:.0}", position[1]),
                    "Negative Y is up; disables camera follow.",
                ),
                (
                    Item::LightAxis(2),
                    "Light Z",
                    format!("{:.0}", position[2]),
                    "Arrows move fixed light by 500 world units.",
                ),
                (
                    Item::LampLights,
                    "Lantern / prop lights",
                    on(light.lamps),
                    "Recognised bright prop panels emit light; packs can override their materials and placement.",
                ),
                (
                    Item::ShadowCount,
                    "Shadowed point lights",
                    light.shadow_count.to_string(),
                    "0-8 nearby shadow casters with gradual handovers; six views per source. Other lamps remain lit without dynamic shadows. High/Ultra cover more shadow casters before you approach.",
                ),
                (
                    Item::LightMarkers,
                    "Light source markers",
                    on(light.markers),
                    "Label active sources and shadow casters.",
                ),
                (
                    Item::FocusLight,
                    "Inspect nearest light",
                    "Enter".into(),
                    "Focus free camera on a nearby lantern or flame and show source labels.",
                ),
                (
                    Item::LightSourceSize,
                    "Light source size",
                    light.source_size.to_string(),
                    "Finite emitter radius in world units. Softens grating shadows as they travel; 0 restores point sources.",
                ),
                (
                    Item::ShadowSoftness,
                    "Shadow filtering radius",
                    light.softness.to_string(),
                    "0: bilinear; 1-8: nine-tap soft edges.",
                ),
                (
                    Item::FlameMotion,
                    "Flame light / shadow motion",
                    format!("{}%", light.flame_motion),
                    "Gentle flame flicker and moving shadow edges. Reuses cached shadow maps; does not move lights or affect gameplay. 0: steady lights.",
                ),
                (
                    Item::HeatShimmer,
                    "Flame heat shimmer",
                    format!("{}%", light.heat_shimmer),
                    "Local heat distortion above flames and lanterns. Requires dynamic lighting and HDR image finishing. Foreground objects and the interface stay clear. 0: off.",
                ),
            ]
        }
    };
    if runtime == super::runtime::Runtime::Kurenai && page == Page::Camera {
        entries.insert(1, (
            Item::KurenaiAllAreas,
            "Always load all areas",
            on(s.kurenai_all_areas),
            "Show the whole stage with the F2 free camera. Animations and effects stay frozen in unloaded areas. Actors, collision and triggers still follow the players. F8 restores normal scenery.",
        ));
    }
    if xbox && page == Page::Camera {
        entries.insert(1, (
            Item::RfdAllAreas,
            "Always load all areas",
            on(s.rfd_all_areas),
            "Keep the whole stage visible as you fly away from the player. Uses extra memory. Enemies, moving props, collision and triggers still follow the player. F8 restores normal scenery.",
        ));
    }
    if (xbox || runtime == super::runtime::Runtime::Kurenai) && page == Page::Graphics {
        let position = entries
            .iter()
            .position(|entry| entry.0 == Item::StealthCamera)
            .map_or(entries.len(), |i| i + 1);
        entries.insert(position,(
            Item::StealthBlur,
            "Stealth-kill motion blur",
            on(s.graphics.stealth_blur),
            "Keep the original blur during stealth kills. Turn off for a clearer view. Camera cuts, stage effects, flashes and kill timing stay the same.",
        ));
    }
    if xbox && page == Page::Graphics {
        entries.push((
            Item::RfdWidescreen,
            "Aspect ratio",
            if s.rfd_widescreen { "16:9" } else { "4:3" }.into(),
            "16:9 shows more of the world on each side. Keeps the HUD in proportion. Title screens, movies and F8 retro view stay at 4:3.",
        ));
    }
    if runtime == super::runtime::Runtime::Kurenai && page == Page::Camera {
        let nav = &s.navigation;
        entries.extend([
            (Item::MouseSensitivity, "Orbit mouse sensitivity", format!("{}%", nav.mouse_sensitivity),
                "Adjust mouse rotation while following an actor. Shared with the other games’ orbit cameras."),
            (Item::StickSensitivity, "Orbit stick sensitivity", format!("{}%", nav.stick_sensitivity),
                "Adjust how fast the right stick orbits the selected actor."),
            (Item::StickDeadzone, "Orbit stick deadzone", format!("{}%", nav.deadzone),
                "Ignore small stick movements when following an actor. Kurenai’s own controls retain the PS2 thresholds."),
            (Item::InvertCameraX, "Invert camera horizontal axis", on(nav.invert_x),
                "Reverse horizontal camera movement and aiming for mouse and stick."),
            (Item::InvertCameraY, "Invert camera vertical axis", on(nav.invert_y),
                "Reverse vertical camera movement and aiming for mouse and stick."),
            (Item::RecenterOrbit, "Recenter behind actor", "Recenter".into(),
                "Face the same direction as the actor you are following. You can also middle-click or press the right stick."),
        ]);
    }
    if runtime == super::runtime::Runtime::Kurenai
        && d.kurenai.coop
        && matches!(
            page,
            Page::Experiment | Page::Actor | Page::Bleeding | Page::Lighting
        )
    {
        entries.insert(0, (
            Item::KurenaiPlayer,
            "Practice player",
            format!("{} · {}", d.kurenai.player + 1, ["Rin", "Ayame"][d.kurenai.hero]),
            "Choose whose position, light, bag, health and techniques to edit. God mode and Never noticed apply to both players.",
        ));
    }
    if runtime == super::runtime::Runtime::Kurenai && page == Page::Actor {
        entries.push((
            Item::ClickTeleport,
            "Click to teleport",
            on(d.click_teleport),
            "Move the practice player to each selected surface.",
        ));
    }
    if runtime == super::runtime::Runtime::Kurenai && matches!(page, Page::Sky | Page::Time) {
        for (item, label, value, _) in &mut entries {
            match item {
                Item::Shadows => *label = "Sky shadows",
                Item::DirectionalRadius => {
                    *value = format!("{} m", s.graphics.lighting.directional.radius)
                }
                Item::FogTint if s.graphics.post.fog_tint == 0 => *value = "Disc".into(),
                _ => {}
            }
        }
    }
    if runtime == super::runtime::Runtime::Kurenai && page == Page::Lighting {
        entries.retain(|row| row.0 != Item::Shadows);
        for (item, label, _, _) in &mut entries {
            match item {
                Item::LightRadius => *label = "Lamp / movable light radius",
                Item::LampLights => *label = "Lamp / lantern lights",
                Item::FlameMotion => *label = "Flame flicker",
                Item::ShadowCount => *label = "Shadowed scenery lights",
                Item::LightSourceSize => *label = "Emitter radius (mm)",
                _ => {}
            }
        }
    }
    if runtime == super::runtime::Runtime::Kurenai && page == Page::ImageEffects {
        let post = &s.graphics.post;
        entries.push((
            Item::FogTint,
            "Distance fog color",
            ["Disc", "Night blue", "Warm dusk", "Gray mist"][post.fog_tint as usize].into(),
            "Choose the stage’s original fog or a tint for distant surfaces. Requires fog and image effects.",
        ));
        entries.push((
            Item::Haze,
            "Atmospheric haze",
            format!("{}%",post.haze),
            "Increase fog between near and distant surfaces. Fog distance and the visibility of enemies stay unchanged. Requires fog and image effects.",
        ));
    }
    if let Some(actions) = ps2_actions
        && page == Page::Movement
    {
        entries.push((
            Item::KurenaiRepeatJumps,
            "Repeat air jumps",
            on(actions.repeat_jumps),
            "Press Jump again during a second jump to keep climbing. Each jump needs a fresh press after takeoff. Replaces wall kicks and wall runs while enabled. Local play only.",
        ));
    }
    if runtime == super::runtime::Runtime::Kurenai && page == Page::General {
        let language = |english| {
            if english {
                "English".to_string()
            } else {
                "Japanese".to_string()
            }
        };
        entries.insert(0, (
            Item::KurenaiEnglishMenus,
            "Menu language",
            language(s.kurenai_english_menus),
            "Switch menu labels, choices and pause objectives. Some text embedded in artwork stays Japanese. The menu guide is optional.",
        ));
        entries.insert(1, (
            Item::KurenaiEnglishSubtitles,
            "Subtitle language",
            language(s.kurenai_english_subtitles),
            "Turn on Subtitles in the game's Display options. English uses the port's translation or the Fatal Shadows subtitles imported at the desktop title screen. Movies and voices stay Japanese.",
        ));
        entries.insert(2, (
            Item::KurenaiMenuGuide,
            "English menu guide",
            on(s.kurenai_menu_guide),
            "Show the current choice and PS2 buttons in English. Read mission objectives at Mission Select and during pause. Works with either menu language.",
        ));
    }
    if runtime == super::runtime::Runtime::Kurenai && page == Page::Graphics {
        entries.push((
            Item::KurenaiWidescreen,
            "Aspect ratio",
            if s.kurenai_widescreen { "16:9" } else { "4:3" }.into(),
            "16:9 reveals more scenery on each side of the player. Menus, movies, story scenes and the F8 comparison retain 4:3 framing.",
        ));
        entries.push((
            Item::KurenaiSplit,
            "Local split screen",
            s.kurenai_split.label().into(),
            "Place player one on the left or on top. Auto fit chooses the layout with the larger picture for each player. Shared scenes and online play use one view.",
        ));
        entries.push((
            Item::SharpText,
            "High-definition text",
            on(s.sharp_text),
            "Sharpen disc lettering in subtitles, pause objectives, HUD numbers and selected menu labels. F8 restores the original edges.",
        ));
        entries.push((
            Item::KurenaiPartnerMarker,
            "Partner on map",
            on(s.kurenai_partner_marker),
            "Show a blue arrow for your partner’s position and facing on the same map page. Your own arrow stays red. Applies to local and network co-op.",
        ));
        entries.push((
            Item::KurenaiHudSize,
            "HUD size",
            format!("{}%", s.kurenai_hud_size),
            "Resize health bars, the alert gauge and inventory for both players. Target indicators stay on the subject. F8 restores 100%.",
        ));
        entries.push((
            Item::KurenaiStageBlur,
            "Stage blur",
            on(s.graphics.stage_blur()),
            "Blur scenery outside the camera’s focus and blend frames in stages that use motion trails. Turn off for a clearer view during play. Distance fog and story scenes are independent.",
        ));
        entries.push((
            Item::KurenaiCompactFlames,
            "Compact torch flames",
            on(s.graphics.kurenai_compact_flames),
            "Keep torch flames from stretching into thin rays. The original flicker, light radius and shadows stay the same. Modern High and Ultra enable this.",
        ));
        entries.push((
            Item::KurenaiCharacterShadows,
            "PS2 character shadows",
            on(s.graphics.kurenai_shadows()),
            "Project the original shadows beneath heroes and other characters. Sky and lamp shadows have their own controls.",
        ));
    }
    if xbox && page == Page::Simulation {
        entries.push((
            Item::RfdUnlockMultiplayer,
            "Unlock multiplayer stages",
            on(s.rfd_unlock_multiplayer),
            "Unlock every local co-op and versus stage. Use F6 or choose Multiplayer with one controller to play them solo on a single screen. Campaign saves stay unchanged.",
        ));
        entries.push((
            Item::RfdFastLoading,
            "Fast stage loading",
            on(s.rfd_fast_loading),
            "Speed through offline stage loading. Turn off to watch the route map at the original speed. Mission intros and online games keep their usual timing.",
        ));
    }
    if runtime == super::runtime::Runtime::Darkness && page == Page::PersistentEffects {
        let labels = [
            "Rikimaru front decapitation",
            "Rikimaru left decapitation",
            "Rikimaru right decapitation",
            "Ayame front decapitation",
            "Ayame left decapitation",
            "Ayame right decapitation",
        ];
        let chances = labels.into_iter().enumerate().map(|(i, label)| {
            (
                Item::RfdStealthHead(i),
                label,
                format!("{}%", s.rfd_stealth_heads[i]),
                "Gameplay edit. Set the chance of decapitation during this stealth kill. The game still checks the victim model and regional settings. Changing the outcome can affect later random events.",
            )
        });
        entries.splice(..0, chances);
    }
    if runtime == super::runtime::Runtime::Taizen {
        entries.retain(|e| runtime.unavailable(e.0).is_none());
        super::taizen::rows(page, s, &mut entries);
    }
    entries
        .into_iter()
        .filter(|(item, _, _, _)| {
            if runtime == super::runtime::Runtime::Kurenai {
                return !(page == Page::Assets && *item == Item::SharpText)
                    && runtime.unavailable(*item).is_none();
            }
            runtime != super::runtime::Runtime::Darkness
                || !matches!(page, Page::PersistentEffects | Page::Movement)
                || runtime.unavailable(*item).is_none()
        })
        .map(|(item, label, value, help)| Row {
            item,
            label,
            value,
            help,
        })
        .collect()
}

impl Menu {
    pub(crate) fn can_reset_selected(&self) -> bool {
        !self.index.in_sidebar() && !self.search.active() && !self.index.empty()
    }

    pub fn indexed() -> Self {
        Self {
            index: super::overlay::index::Index::all(),
            ..Self::default()
        }
    }

    pub fn page(&mut self, direction: i32) {
        if self.combat_sounds.open || self.mix_editor.is_some() {
            return;
        }
        self.select_page(self.page.offset(direction));
    }

    pub(super) fn select_row(&mut self, page: Page, row: usize) {
        self.select_page(page);
        self.row = row;
    }

    pub fn select_page(&mut self, page: Page) {
        self.index = Default::default();
        self.search = Default::default();
        self.tools = Default::default();
        self.page = page;
        self.details = None;
        self.reveal_top = false;
        self.row = 0;
        self.hovered = None;
        self.reveal_row = true;
        self.notice.clear();
        self.edit = None;
    }

    pub fn action(&mut self, action: Action, count: usize) -> Option<i32> {
        if self.search.navigate(action) {
            return None;
        }
        if self.mix_editor.is_some() {
            if matches!(action, Action::Back) {
                self.mix_editor = None;
            }
            return None;
        }
        if self.combat_sounds.open {
            if matches!(action, Action::Back) {
                self.open = false;
            }
            return None;
        }
        if self.campaigns.open {
            if matches!(action, Action::Back) {
                self.campaigns.open = false;
            }
            return None;
        }
        if self
            .index
            .sidebar(action, self.page, self.row, self.tools.at_top())
        {
            self.hovered = None;
            self.reveal_row = !self.index.in_sidebar();
            return None;
        }
        if self.index.tools_only() && !matches!(action, Action::Back) {
            self.tools.navigate(action);
            return None;
        }
        if self.index.navigate(action, &mut self.page, &mut self.row) {
            self.hovered = None;
            self.details = None;
            self.reveal_row = true;
            return None;
        }
        match action {
            Action::Back => self.open = false,
            Action::Up => self.row = (self.row + count - 1) % count,
            Action::Down => self.row = (self.row + 1) % count,
            Action::Left => return Some(-1),
            Action::Right | Action::Confirm | Action::Start => return Some(1),
            Action::Replay => {}
        }
        if matches!(action, Action::Up | Action::Down) {
            self.reveal_row = true;
        }
        None
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Menu {
    pub(crate) fn cycle_moveset(
        &self,
        selected: &str,
        delta: i32,
    ) -> tenchu_assets::Result<String> {
        let choices = &self.moveset_models;
        if choices.is_empty() {
            return Err("Reading connected discs…".into());
        }
        let i = choices
            .iter()
            .position(|(id, _)| id == selected)
            .unwrap_or(0);
        let index = (i as i32 + delta).rem_euclid(choices.len() as i32) as usize;
        Ok(choices[index].0.clone())
    }
}
