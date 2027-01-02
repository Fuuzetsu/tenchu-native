//! PSP-specific values live in taizen.json. Common preferences and presets
//! still use the same store, row widgets and reset actions as the other games.
use super::menu::{Item, Page};
use std::{collections::BTreeMap, path::PathBuf};
use tenchu_taizen::{Language, Wardrobe};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Options {
    pub language: Language,
    pub slot: u8,
    pub smooth: bool,
    pub cross_confirm: bool,
    #[serde(rename = "swap", skip_serializing)]
    pub(crate) legacy_swap: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub touch: Option<crate::touch::Settings>,
    pub muted: bool,
    pub music: u16,
    pub effects: u16,
    pub movies: u16,
    pub wardrobe: Wardrobe,
    pub imported: String,
    pub style: String,
    pub artwork: Option<PathBuf>,
    pub tracks: BTreeMap<String, PathBuf>,
    pub integer_scale: bool,
    pub resolution: u8,
    #[serde(skip)]
    pub european: bool,
}
impl Options {
    pub(crate) fn model(&self) -> String {
        if self.imported.is_empty()
            && let Some(id) = self.wardrobe.player
        {
            format!("pack:taizen/{id}")
        } else {
            self.imported.clone()
        }
    }

    pub(crate) fn select_model(&mut self, id: &str) {
        self.wardrobe.player = id.strip_prefix("pack:taizen/").and_then(|i| i.parse().ok());
        self.imported = if self.wardrobe.player.is_some() {
            String::new()
        } else {
            id.to_owned()
        };
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            language: Language::Japanese,
            slot: 0,
            smooth: false,
            cross_confirm: false,
            legacy_swap: None,
            touch: None,
            muted: false,
            music: 100,
            effects: 100,
            movies: 100,
            wardrobe: Wardrobe::default(),
            imported: String::new(),
            style: String::new(),
            artwork: None,
            tracks: BTreeMap::new(),
            integer_scale: false,
            resolution: 1,
            european: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Language,
    Apply,
    Connect,
    Swap,
    Missions,
    Quit,
    Smooth,
    Integer,
    Resolution,
    Player,
    Others,
    Textures,
    Music,
    Effects,
    Movies,
    Mute,
    Audio,
    Heal,
}

impl Control {
    pub fn button(self) -> bool {
        use Control::*;
        matches!(
            self,
            Apply | Connect | Missions | Textures | Audio | Heal | Quit
        )
    }
}

// EN/ARC/MSEL.BIN textures 134 and 135, indexed by actor profile.
// The order in the PSP character menu is a separate permutation.
pub const NAMES: [&str; 33] = [
    "Rin",
    "Ayame",
    "Rikimaru",
    "Tesshu",
    "Tatsumaru",
    "Onikage",
    "Jyuzou",
    "Shinogi",
    "Shou",
    "Ranzou",
    "Jinnai",
    "Tajima",
    "Yuge",
    "Mr. D",
    "Mifuyu",
    "Ronin",
    "Samurai",
    "Ninja",
    "Kunoichi",
    "Kuroya Ninja",
    "Kuroya Kunoichi",
    "Assassin Villager",
    "Assassin Samurai",
    "Assassin Masseur",
    "Assassin Woman",
    "Fighting Monk",
    "Warrior Priest",
    "Security Guard",
    "Businessman Samurai",
    "Ninken",
    "Kumagorou",
    "Echigoya",
    "Magistrate",
];
// The original three choices are stored as their PSP scale in taizen.json.
pub const SIZES: [&str; 9] = [
    "Native",
    "480 × 272",
    "960 × 544",
    "1440 × 816",
    "1920 × 1088",
    "2400 × 1360",
    "2880 × 1632",
    "3360 × 1904",
    "3840 × 2176",
];

impl Options {
    pub fn resolution_index(&self) -> usize {
        usize::from(self.resolution).min(SIZES.len() - 1)
    }
}

pub fn supported(item: Item) -> bool {
    use Item::*;
    use tenchu_core::effects::RumbleAction;
    matches!(
        item,
        Taizen(_)
            | RfdMoveset(0)
            | MenuButtons
            | Randomizer
            | Preset
            | Retro
            | Fps
            | Performance
            | Focus
            | MenuPause
            | Fullscreen
            | Vsync
            | Hud
            | Volume
            | Reset
            | Fog
            | FogDistance
            | Textures
            | Shading
            | Exposure
            | AssetPack
            | ReloadAssets
            | Post
            | Bloom
            | BloomThreshold
            | Filmic
            | Contrast
            | Saturation
            | Temperature
            | Gamma
            | Vignette
            | Sharpen
            | Occlusion
            | OcclusionRadius
            | FogTint
            | Haze
            | Lighting
            | Shadows
            | BlobShadows
            | LightRadius
            | LightIntensity
            | LightMarkers
            | LightCount
            | ShadowCount
            | FireLights
            | FlameMotion
            | FocusLight
            | DebugLight
            | PlaceLight
            | PlayerLight
            | FollowLight
            | LightAxis(0..=2)
            | DirectionalIntensity
            | DirectionalColor
            | DirectionalAzimuth
            | DirectionalElevation
            | LightAmbient
            | MouseSensitivity
            | StickSensitivity
            | StickDeadzone
            | InvertCameraX
            | InvertCameraY
            | FreeCamera
            | FlightSpeed
            | Fov
            | FocusPlayer
            | FocusActor
            | Actor
            | Overhead
            | SaveCamera
            | RestoreCamera
            | PhotoMode
            | Labels
            | Hitboxes
            | Trail
            | InspectActor
            | Target(0..=2)
            | PlayerPosition
            | CameraPosition
            | Teleport
            | ActorPosition
            | MoveActor
            | GodMode
            | Stealth
            | SightDistance
            | Inventory(_)
            | GiveItems
            | ClearItems
            | Pause
            | Step
            | Speed
            | CutsceneSpeed
            | RewindHistory
            | RewindSpeed
            | Rewind
            | StateSlot
            | SaveState
            | LoadState
            | Screenshot
            | ResetTweaks
            | Vibration
            | VibrationIntensity
            | VibrationAction(RumbleAction::Damage | RumbleAction::Hit | RumbleAction::WeaponClash)
            | GameplayPreset
            | AnalogWalking
            | WalkThreshold
            | IndependentAttacks
            | BehaviorProfiles
            | BehaviorCombat
            | BehaviorIdle
            | BehaviorSeed
            | BehaviorQuickTurns
            | ActorCombat
            | ActorIdle
            | QuickShurikenDodge
            | DetectionDamage
            | DetectionDamageLimit
            | RememberExperiment
            | RememberItems
            | ReduceItemCounts
            | ClickTeleport
            | ClickKill
            | PickTeleport
            | PickActorPosition
            | SnapFloor
            | KillActor
            | RemoveActor
            | FollowActor
            | FollowDistance
            | HairMotion
            | ClothMotion
            | EquipmentMotion
            | BodyMotion
            | MotionStrength
            | MotionResponse
            | MotionWind
            | WeaponReflections
            | BloodWeapons
            | WeaponBloodMetalOnly
            | WeaponBloodCoverage
            | WeaponBloodFlow
            | CharacterRefinement
            | ModelDetail
            | Interpolation
            | SmoothModels
            | Upscale
            | Filtering
            | Magnification
            | SurfaceDetail
            | SurfaceStrength
            | Armor
            | KeepEnemiesActive
            | Sight
            | Collision
            | TimeClock
            | TimeOfDay
            | TimeSpeed
            | SunStrength
            | MoonStrength
            | DayAmbient
            | NightAmbient
            | SunPath
            | DayRelighting
            | Weather
            | WeatherAmount
            | WeatherWind
            | WeatherHeading
            | WeatherQuality
            | WeatherDistance
            | Wetness
            | RainReflections
            | PuddleCoverage
            | PoolingSpeed
            | RainHaze
            | RainStreaks
            | RunoffAmount
            | SnowCover
            | SnowDrift
            | Footprints
            | StormLightning
            | StormBolts
            | StormInterval
            | StormThunder
            | ThunderStyle
            | RainVolume
            | WindVolume
            | FootprintSeconds
            | ClearFootprints
            | ClearWeather
            | RoofRunoff
            | Water
            | WaterReflective
            | WaterRipples
            | WaterReflections
            | WaterFlow
            | WaterFoam
            | WaterDetail
            | ContactSparks
            | SparkDensity
            | ContactSplashes
            | ContactScatter
            | BloodPreset
            | BloodHit
            | BloodDrips
            | BloodDeath
            | BloodGround
            | BloodRetain
            | BloodFadeSeconds
            | BloodConform
            | BloodModels
            | BloodRunoff
            | BloodyFootprints
            | CorpseSmears
            | BloodPlayerDeath
            | BloodAmount
            | BloodDeathSize
            | BloodSeconds
            | BloodSpurts
            | DeathGush
            | GushStyle
            | GushSeconds
            | BloodMarks
            | BloodMemory
            | ClearBlood
            | Bleeding
            | BleedingDetails
            | BleedChance
            | BleedSeconds
            | BleedDamage
            | BandageLoadout
            | Bandages
            | UseBandage
            | MedicineBleeding
    )
}

type Entry = (Item, &'static str, String, &'static str);
pub fn rows(page: Page, settings: &super::Settings, entries: &mut Vec<Entry>) {
    use Control::*;
    use Item::Taizen;
    let s = &settings.taizen;
    let on = |v| {
        if v {
            "On".to_string()
        } else {
            "Off".to_string()
        }
    };
    let hero = |id: Option<u8>| {
        id.and_then(|n| NAMES.get(usize::from(n)))
            .copied()
            .unwrap_or("Original")
            .to_owned()
    };
    for (item, label, _, _) in entries.iter_mut() {
        if *item == Item::GiveItems {
            *label = "Refill carried equipment";
        }
    }
    match page {
        Page::General => {
            entries.splice(0..0, [
                (Taizen(Language),"Game language",s.language.name().into(),"Choose Japanese or a translation from the European disc. Apply below to restart in this language."),
                (Taizen(Apply),"Apply language and return to title","Apply".into(),"Save first. Restart the game with the selected menus, dialogue, artwork and movies."),
                (Taizen(Connect),"Time of the Assassins",if s.european {"Reconnect…"}else{"Connect…"}.into(),"Choose the European ULES-00277 ISO or CHD to use English, French, German, Spanish and Italian."),
                (Taizen(Swap),"PSP menu confirm",if s.cross_confirm {"Cross"} else {"Circle"}.into(),"Choose the confirm button for every PSP menu and save prompt. The other button goes back. This leaves movement and combat bindings alone."),
            ]);
            let i = entries.iter().position(|e|e.0==Item::Reset).unwrap_or(entries.len());
            entries.splice(i..i,[
                (Taizen(Mute),"Mute audio", on(s.muted),"Silence game audio without changing the mix."),
                (Taizen(Music),"Music volume",format!("{}%",s.music),"Adjust disc and replacement music before master volume."),
                (Taizen(Effects),"Effects and voices",format!("{}%",s.effects),"Adjust PSP sound effects and voices together."),
                (Taizen(Movies),"Movie volume",format!("{}%",s.movies),"Adjust pre-rendered movie soundtracks."),
                (Taizen(Audio),"Mission music and track replacements","Open…".into(),"Preview and swap music from connected games or replace the current track with a local file."),
                (Taizen(Missions),"Quick launcher / F6","Open…".into(),"Start practice with any character or open two linked multiplayer lobbies. Practice uses a temporary copy of the campaign."),
                (Taizen(Quit),"Quit game","Quit…".into(),"Close the game after confirmation. Save progress first."),
            ]);
        }
        Page::Graphics => entries.extend([
            (Taizen(Resolution),"Rendering resolution",SIZES[s.resolution_index()].into(),"Native follows the window, fitting a widescreen picture without cropping. Fixed sizes draw at 1× to 8× PSP resolution regardless of window size. Lower this for speed. Movies keep their source resolution."),

            (Taizen(Smooth),"Smooth display scaling",on(s.smooth),"Use linear filtering when fitting the final image to the window."),
            (Taizen(Integer),"Integer display scaling",on(s.integer_scale),"Use whole pixel multiples when the rendered image fits in the window."),
        ]),
        Page::Assets => entries.insert(0,(Taizen(Textures),"Texture replacements","Manage…".into(),"Export originals from this frame, select a PNG folder, reload edited textures or disconnect the folder.")),
        Page::PlayerModel => entries.extend([
            (Taizen(Player),"Player model",s.model(),"Choose a native outfit or fit a body from any connected game. Original follows the selected character."),
            (Item::RfdMoveset(0),"Moveset",s.style.clone(),super::menu::BORROWED_MOVES),
            (Taizen(Others),"Other actors",hero(s.wardrobe.others),"Replace the appearance of other actors with a Taizen costume."),
        ]),
        Page::Experiment => entries.insert(0,(Taizen(Heal),"Refill health","Refill".into(),"Restore the living player to maximum health during a solo mission.")),
        Page::Actor => entries.extend([
            (Item::RemoveActor,"Remove selected actor","Remove".into(),"Queue removal through the PSP enemy manager. This can change mission progress."),
            (Item::PickActorPosition,"Pick actor destination","Pick".into(),"Select a floor or wall in the scene to move the selected actor."),
            (Item::ActorPosition,"Use selected actor position","Copy".into(),"Copy the actor's position into the coordinates."),
            (Item::MoveActor,"Move selected actor","Move".into(),"Place the actor at the specified coordinates. This can change mission progress."),
        ]),
        _=>{}
    }
}

pub fn help(item: Item, fallback: &'static str) -> &'static str {
    use Item::*;
    match item {
        Fps => "Show the frame rate, game tick, active renderer and drawing resolution.",
        AnalogWalking => "Use a light tilt to walk, or hold the Walk key or L3 while moving.",
        WalkThreshold => "Choose the stick travel where a walk turns into a run.",
        MenuButtons => "Confirm and back in native tools. Use PSP menu confirm for game screens.",
        Fog => {
            "Turn off distance fog to draw the full map and active enemies beyond the PSP cutoff. Enemy sight is unchanged."
        }
        KeepEnemiesActive => {
            "Keep distant enemies thinking and patrolling. Free camera and extended views show active enemies and their weapons. This changes gameplay."
        }
        FogDistance => {
            "Move the fog and the visible terrain limit together. The PSP distance is 100%."
        }
        Preset => {
            "Use shared graphics presets for PSP material filtering, lighting, exposure and image effects. Resolution and window scaling are independent."
        }
        Retro => {
            "Temporarily show the original 480 × 272 image with disc textures and lighting. F8 returns to your graphics."
        }
        AssetPack => {
            "Use the HD pack and local PNGs for Shinobi Taizen. Download the pack on this page. F8 temporarily restores disc artwork."
        }
        ReloadAssets => {
            "Reload the Taizen pack and local PNGs. A failed reload keeps the current images."
        }
        Hud => "Show the PSP overlay during play. Menus and cutscenes stay visible.",
        Post => {
            "Process the rendered mission before drawing its HUD. Retro comparison disables image effects."
        }
        Randomizer => {
            "Shuffle the mission order and playable characters with a reusable seed. Randomized practice uses a temporary campaign."
        }
        Lighting => {
            "Use directional, ambient, fire and movable lights. The camera light is temporary."
        }
        Shadows => {
            "Use the current view’s depth to check shadows from local lights. Off-screen objects cannot cast these shadows."
        }
        BlobShadows => "Draw the original PSP character shadow pass.",
        LightAxis(_) => "Move the light by 50 centimetres per step. Negative Y points up.",
        FireLights => "Light nearby surfaces from burning models.",
        LightCount => "Maximum number of simultaneous fire lights, nearest first.",
        ShadowCount => "Limit the number of local lights that check the scene for occlusion.",
        FocusLight => "Aim the camera at the movable light or nearest burning model.",
        Performance => {
            "Chart CPU simulation, rewind, rasterization and presentation time. Open F1 to freeze or clear the samples."
        }
        Speed => {
            "Set the pace of solo gameplay. Every game tick runs. Altered speeds mute sound. Menus and linked play run at normal speed."
        }
        CutsceneSpeed => "Speed up solo story scenes and movies. Accelerated playback is silent.",
        Rewind => {
            "Review earlier solo mission frames. Ctrl+F12 starts or pauses playback. F3 resumes play at this frame."
        }
        LoadState => {
            "Load this campaign's solo mission slot and pause. Press F3 to resume. Music restarts."
        }
        SaveState => {
            "Save a solo mission in this campaign's selected slot. Practice remains separate from story progress."
        }
        ResetTweaks => {
            "Restore normal speed and guard vision. Turn off god mode and stealth. Keep mission progress and equipment."
        }
        Reset => {
            "Reset shared preferences and Taizen display and audio options. Keep saves, connected discs, language and replacement files."
        }
        IndependentAttacks => {
            "Allow several guards to take their attack turns together. The PSP still checks whether a target can be hit."
        }
        BehaviorProfiles => {
            "Use the selected combat and patrol preferences in solo missions. Choose a guard below to override them."
        }
        BehaviorCombat => {
            "Prefer retreat, advancing, guarding distance, sidestepping or holding position when the PSP selects a combat move."
        }
        BehaviorIdle => {
            "Use the authored route, skip optional pauses, hold position or turn toward the player during normal patrols."
        }
        BehaviorQuickTurns => "Double the turn limit when guards turn toward their combat target.",
        QuickShurikenDodge => "Choose the PSP evasive step when a guard reacts to aimed weapons.",
        ClickTeleport => "Click a spot on the collision mesh to move there. Escape cancels.",
        ClickKill => "Click a visible enemy to apply lethal damage. Escape cancels.",
        PickTeleport => "Select a destination on the collision mesh. Escape cancels.",
        CharacterRefinement => {
            "Curve skinned triangles along their vertex normals. Original uses the PSP mesh."
        }
        FollowActor => {
            "Keep the camera behind the selected actor while the player moves. Select again to stop following."
        }
        Armor => "Toggle the PSP armour modifier on the current player.",
        BloodModels => "Tint wounds on injured actors. Cosmetic only.",
        BleedingDetails => {
            "Show the remaining time and bandage supply on the game screen while bleeding."
        }
        UseBandage => {
            "Treat the player on the next active mission tick. This consumes one bandage while bleeding."
        }
        Weather => {
            "Select a weather pattern. Random uses the forecast controls. Original restores the disc scene."
        }
        ContactSplashes => "Add water sprays to moving footsteps on wet ground.",
        Actor => "Cycle through active mission actors. The player is first.",
        Teleport => {
            "Move the player to these coordinates in a solo mission. Use a position above solid ground."
        }
        GodMode => {
            "Protect the player from health loss during solo play. Scripted failure conditions still apply."
        }
        Stealth => {
            "Prevent guards from acquiring the player through normal sight checks. Scripted sequences and existing alerts continue."
        }
        GiveItems => {
            "Refill the carried items in your solo mission without changing campaign stock."
        }
        ClearItems => "Empty the current mission's consumables. Campaign stock stays unchanged.",
        Inventory(_) => {
            "Choose 0 to remove this item or carry up to 25. Reset to restore the mission’s starting quantity."
        }
        RememberItems => {
            "Remember quantities for edited equipment when it is carried in another solo mission. Turning this off forgets the saved counts in all games."
        }
        _ => fallback,
    }
}

#[test]
fn shared_pages_have_taizen_controls() {
    use crate::settings::{menu::rows_for, runtime::Runtime};
    let runtime = Runtime::Taizen;
    let mut settings = super::Settings::default();
    settings.graphics.set_preset(super::presets::MODERN_HIGH);
    let mut controls = Vec::new();
    for &page in runtime.pages() {
        let rows = rows_for(runtime, page, &settings, &Default::default(), false);
        assert!(!rows.is_empty(), "Empty page {}", page as usize);
        for row in rows {
            assert!(
                runtime.unavailable(row.item).is_none(),
                "Disabled row {}",
                row.label
            );
            assert!(!row.label.is_empty() && !row.help.is_empty());
            controls.push(row.item);
        }
    }
    for item in [
        Item::Interpolation,
        Item::Weather,
        Item::BloodPreset,
        Item::Randomizer,
        Item::Rewind,
        Item::GodMode,
        Item::Taizen(Control::Language),
        Item::PlayerLight,
    ] {
        assert!(controls.contains(&item), "Missing required setting");
    }
}
