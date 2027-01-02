use super::{menu::Item, overlay::Edit};

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum Runtime {
    #[default]
    Gaisen,
    Tenchu2,
    Darkness,
    Kurenai,
    Taizen,
}

impl Runtime {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn destination(self) -> crate::startup::Destination {
        use crate::startup::Destination;
        match self {
            Self::Gaisen => Destination::Gaisen,
            Self::Tenchu2 => Destination::Tenchu2,
            Self::Darkness => Destination::Darkness,
            Self::Kurenai => Destination::Kurenai,
            Self::Taizen => Destination::Taizen,
        }
    }
    pub(super) fn filters(self) -> [&'static str; 7] {
        let original = match self {
            Self::Darkness => "Xbox",
            Self::Kurenai => "PS2",
            Self::Taizen => "PSP",
            Self::Gaisen | Self::Tenchu2 => "Nearest",
        };
        [
            original,
            "Bilinear",
            "Trilinear",
            "2x aniso",
            "4x aniso",
            "8x aniso",
            "16x aniso",
        ]
    }

    pub fn pages(self) -> &'static [super::menu::Page] {
        use super::menu::Page;
        if matches!(self, Self::Kurenai | Self::Taizen) {
            &Page::ALL[..Page::Tenchu2 as usize]
        } else {
            &Page::ALL
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Gaisen => "Shinobi Gaisen",
            Self::Tenchu2 => "Tenchu 2",
            Self::Darkness => "Return from Darkness",
            Self::Kurenai => "Tenchu Kurenai",
            Self::Taizen => "Shinobi Taizen",
        }
    }

    pub fn help(self, item: Item, fallback: &'static str) -> &'static str {
        if self == Self::Taizen {
            return super::taizen::help(item, fallback);
        }
        if self == Self::Kurenai {
            return match item {
                Item::CutsceneSpeed => {
                    "Multiply the simulation rate during story scenes, gallery playback and movies. Hold Backspace for Max. Playback outside normal speed is silent. Game menus and network rooms keep their usual timing."
                }
                Item::Speed => {
                    "Set the offline game rate. Unlimited runs as many complete ticks as possible between displays. F4 still advances one tick. Game menus and network rooms stay at normal speed."
                }
                Item::DistantDoors => {
                    "Show doors, breakable objects and other scenery beyond both players’ rooms with Always load all areas and the F2 free camera. Moving objects stay where they stopped. Triggers, sound and collision follow the players."
                }
                Item::BloodRunoff => {
                    "Let spray striking fixed walls and retained marks on slopes run downhill. Requires retained or timed ground blood. Switching off stops new trails. Clear blood also removes existing trails."
                }
                Item::BloodModels => {
                    "Keep soft stains at fresh hit contacts on both heroes and guards. They follow body motion and clothing detail. Separate gear and loose cloth stay clean. Clear blood removes the stains."
                }
                Item::BloodWeapons => {
                    "Direct blade hits stain drawn swords and other verified blades. Swings shed wet drops. Stowed weapons keep their coating until drawn again. Clear blood or switching weapons removes it."
                }
                Item::WeaponBloodMetalOnly => {
                    "Restrict the coating to the blade or tip. Turn off to include the handle and guard of the same weapon. Scabbards, bows and knuckles stay clean."
                }
                Item::WeaponBloodCoverage => {
                    "Adjust stain coverage on equipped weapons. Zero hides the stain. Wet drops and other blood effects are independent."
                }
                Item::WeaponBloodFlow => {
                    "Set how quickly wet streaks move with gravity and drip from the lower end. Zero keeps streaks fixed and drips from the tip. Dry coatings stop moving."
                }
                Item::WeaponReflections => {
                    "Reflect the sky and nearby lights on drawn swords and other blades. Requires textures and shading. Indoor lighting keeps sky reflections out of covered areas. Zero keeps only the original moving shine."
                }
                Item::HeroModels => {
                    "Refine nearby Rin and Ayame outfits twice, including in split-screen and story scenes. Keeps the original animation, faces, weapons and clothing motion. Overrides Character surfaces and Character contours for heroes."
                }
                Item::CharacterRefinement => {
                    "Subdivide nearby character bodies and smooth lighting across matching seams. Refined uses one pass and Fine uses two. Open edges stay attached. Overrides Character contours."
                }
                Item::ModelDetail => {
                    "Curve the silhouettes of nearby characters using their surface angles. Character surfaces and High-detail heroes take priority."
                }
                Item::SmoothModels => {
                    "Smooth lighting where nearby body triangles meet, keeping sharp creases and separate joints. Requires shading."
                }
                Item::GrappleDetail => {
                    "Draw a braided rope along the grapple’s original path and smooth the hook from your disc. Launch timing and collisions stay the same."
                }
                Item::Gunfire => {
                    "Add directional flashes and smoke to the bamboo gun and cannon, with impact flashes for the bamboo gun. Nearby characters catch the flash when shading is enabled."
                }
                Item::ContactScatter => {
                    "Kick up settled snow and splash through rain puddles when heroes or guards step, jump or land. Cover blocks the effect."
                }
                Item::ContactSplashes => {
                    "Add droplets and spreading ripples to water contacts. Both cameras follow the original splash timing and water level."
                }
                Item::ContactSparks => {
                    "Add a flash and moving sparks at weapon blocks, deflections and clashes. The original strike effects still play."
                }
                Item::SparkDensity => {
                    "Adjust the number of extra sparks per impact from 0 to 300%. Zero leaves only the original PS2 effects."
                }
                Item::BloodPreset => {
                    "Apply the shared Original, Modern or Exaggerated blood preset. Kurenai uses hit spray, wounds, death bursts, pools and marks. The original content option and combat rules still apply."
                }
                Item::BloodDrips => {
                    "Add droplets at fresh wounds on either hero and enemies. Choose square Original, rounded Original HD or stretched Modern drops. This effect does not affect health."
                }
                Item::BloodSeconds => {
                    "Set the duration of the extra drips and spurts after a hit. Zero stops new droplets."
                }
                Item::BloodSpurts => {
                    "Add a pulsing spray in the direction of each hit. The spray weakens as the wound ages. Zero keeps drips alone."
                }
                Item::GushStyle => {
                    "Choose how extra bursts look when a character dies. This requires a death pool style other than Off."
                }
                Item::DeathGush => {
                    "Set the strength of the extra upward bursts that follow a fallen character. Zero keeps the original death effects."
                }
                Item::GushSeconds => {
                    "Set the duration of extra death bursts on both heroes and enemies. It is independent of wound duration."
                }
                Item::BloodHit => {
                    "Choose Off, Original, Original HD for smoother edges, or Modern for softer colored spray. Includes blade trails from hits and story bursts."
                }
                Item::BloodGround => {
                    "Change the floor marks left by a hit. Modern keeps settled marks. Original and Original HD use the game’s timing unless you change retention or fade."
                }
                Item::BloodWaterSeconds => {
                    "Diffuse fresh ground marks and death pools in shallow water. Choose how many seconds they take to disperse. Zero disables diffusion."
                }
                Item::BloodWaterFlow => {
                    "Move blood with the scrolling water surface. Zero keeps it in place as it spreads. Still ponds and reversing waves have no steady current."
                }
                Item::BloodRetain => {
                    "Keep Original or Original HD floor marks and death pools after the game reuses their slots. Both views share one history."
                }
                Item::BloodyFootprints => {
                    "Walk through a retained mark or pool to leave prints. Each sole fades over eight steps. Prints share the ground mark limit and fade time."
                }
                Item::CorpseSmears => {
                    "Moving a fallen body through retained blood leaves short smears where it touches the floor. Lifting the body stops the trail."
                }
                Item::BloodConform => {
                    "Fit retained Original and Original HD floor marks and pools to stage slopes and ledges. Off keeps the original corners. Modern always follows the stage."
                }
                Item::BloodFadeSeconds => {
                    "Set how long each Original or Original HD ground mark remains visible. It fades over the final second. Retain original blood takes priority."
                }
                Item::BloodMarks => {
                    "Limit stored marks on the ground and on bodies separately. Each death pool uses four ground marks. Zero removes this limit."
                }
                Item::BloodMemory => {
                    "Limit storage for ground and body marks separately in MiB. Old marks disappear first. Zero removes the memory limit."
                }
                Item::ClearBlood => {
                    "Clear retained floor marks, pools and stains on bodies and blades for both players. Leaves health, bleeding and active hit spray unchanged."
                }
                Item::BloodDeath => {
                    "Choose how the four parts of a death pool are drawn after landing. Off hides the pool."
                }
                Item::BloodDeathSize => {
                    "Scale each part of a death pool around its own point of contact with the floor."
                }
                Item::BloodAmount => {
                    "Set the opacity of hit spray, floor marks and pools. Zero hides all three. This does not change damage or the Bleeding option."
                }
                Item::Water => {
                    "Draw stage water at full resolution with smooth waves and highlights. Requires textures and shading. Turn off to restore the original randomized scanlines. Menu water is unchanged."
                }
                Item::WaterReflective => {
                    "Add stronger glancing reflections of the night sky and highlights from nearby lights. Requires Modern water. Scene objects keep their original appearance."
                }
                Item::WaterRipples => {
                    "Control the strength of extra wave normals on stage water. Distant detail fades to reduce shimmer. Zero leaves a smooth surface."
                }
                Item::WaterReflections => {
                    "Set the strength of extra sky and light reflections. At zero, only the independent waterfall effects remain."
                }
                Item::WaterFlow => {
                    "Set the speed of added ripples. Zero freezes them while original texture animation and scanlines continue."
                }
                Item::WaterFoam => {
                    "Add moving foam to steep water surfaces. Flat pools retain the original texture and optional reflections."
                }
                Item::WaterSpray => {
                    "Add droplets along open waterfall edges. Terrain and other depth-writing objects can hide the spray."
                }
                Item::WaterDetail => {
                    "Curve connected waterfall faces. Curved and Fine use four and eight divisions per edge. Open edges stay pinned. Original keeps the game geometry."
                }
                Item::Weather => {
                    "Original keeps PS2 weather. Clear hides rain, splashes and lightning. Optional weather can add rain, wind and thunder. Random starts clear and follows the forecast. Leaves, mist, scene sounds and gameplay keep their original behavior."
                }
                Item::WeatherAmount => {
                    "Set the density of optional rain or snow and the strength of added rain sounds. The map’s rain height and fixed walls and roofs shelter the particles."
                }
                Item::WeatherWind => {
                    "Tilt added rain and snow and carry optional autumn leaves during precipitation. Stronger wind lengthens blowing snow in a blizzard and increases wind sounds. Original stage wind stays active."
                }
                Item::WeatherHeading => {
                    "Choose the drift direction for extra leaves, rain and snow. Zero degrees points along positive Z and 90 degrees along positive X."
                }
                Item::WeatherQuality => {
                    "Set the particle budget and shelter map resolution. Low uses 384 particles and 256-pixel maps, Medium 896 and 512, High 1,792 and 1,024. Storms can increase particle counts."
                }
                Item::WeatherDistance => {
                    "Set how far optional particles can be seen in metres. Nearby drops and distant precipitation share the same budget."
                }
                Item::Wetness => {
                    "Rain darkens exposed stage surfaces. Changing the mode recalculates buildup for the current weather time. Random dries gradually between spells. Clear and Original remove added weather immediately."
                }
                Item::RainReflections => {
                    "Set the strength of sky highlights on wet surfaces and ripples in puddles. Zero keeps wet darkening without added reflections."
                }
                Item::PuddleCoverage => {
                    "Set the coverage of shallow, reflective pools on nearly level exposed ground. Puddles leave collision and the stage’s original water unchanged."
                }
                Item::PoolingSpeed => {
                    "Change how quickly rain builds wetness and puddles. At full rain and 1× speed, surfaces wet in about 20 seconds and pools fill over the next minute."
                }
                Item::SnowCover => {
                    "Let snow build up on exposed stage surfaces and dust windward walls. Snow melts between spells in Random weather. Both cameras share one timeline."
                }
                Item::Footprints => {
                    "Both heroes and patrolling enemies leave tracks on exposed floors as snow builds up. F8 hides them."
                }
                Item::FootprintSeconds => {
                    "Set how many seconds of full snowfall cover a fresh track. Lighter snow takes longer."
                }
                Item::ClearFootprints => {
                    "Remove the tracks in both views. Snow cover and weather stay the same."
                }
                Item::SnowDrift => {
                    "Soften the edges of snow cover under shelter. Stronger drift spreads snow farther into sheltered areas. Weather detail controls the map resolution."
                }
                Item::RainHaze => {
                    "Add distance haze in rain and blizzards. Walls and roofs shelter the view. This works independently of the original stage fog."
                }
                Item::RoofRunoff => {
                    "Let rain run down exposed slopes and drip from fixed roof edges. Rain streak visibility can be zero while roof drips are active."
                }
                Item::RunoffAmount => {
                    "Set the flow on wet roofs. Rain intensity and pooling speed determine how soon drips start. Zero hides roof runoff."
                }
                Item::RainStreaks => {
                    "Set the width and visibility of rain streaks and the brightness of splashes. Zero hides both. Lightning uses its own setting."
                }
                Item::StormLightning => {
                    "Set the brightness of optional flashes and bolts during Rainstorm or Snowstorm. Fixed overhead shelter blocks the flash at the camera. Zero hides both while allowing thunder."
                }
                Item::StormBolts => {
                    "Show branching lightning bolts in addition to the sky flash in optional storms. Walls and terrain hide the bolts behind them."
                }
                Item::StormInterval => {
                    "Average seconds between strikes. Thunder follows each flash with a short delay. Timing follows the recorded weather clock, independent of gameplay randomness."
                }
                Item::StormThunder => {
                    "Set the volume of delayed thunder during Rainstorm and Snowstorm. Thunder can play with lightning hidden. Zero mutes added thunder."
                }
                Item::ThunderStyle => {
                    "Choose the sound of thunder during optional storms. The timing of strikes stays the same."
                }
                Item::RainVolume => {
                    "Add rain sounds during Rain and Rainstorm. Shelter muffles the sound at the local camera, or the first camera in split screen. The game’s sound effects volume applies."
                }
                Item::WindVolume => {
                    "Add wind sounds during a blizzard. Stronger wind is louder. Cover along the wind direction muffles the sound at the local camera."
                }
                Item::ClearWeather => {
                    "Switch to Clear now. Hides precipitation and environmental lightning while keeping leaves, mist, stage sounds and story effects."
                }
                Item::Post => {
                    "Apply image effects to the 3D scene before the HUD and subtitles. Each co-op camera uses its own image and depth. Original and F8 turn effects off."
                }
                Item::OcclusionRadius => {
                    "Contact shading radius in millimetres. Larger values shade broader corners."
                }
                Item::Reset => {
                    "Restore preferences for all games, clear rewind history and reset debug tools. Keep campaigns, missions, both heroes’ equipment and any edits to actors. This also resets tools in the session suspended by F7."
                }
                Item::SurfaceDetail => {
                    "Infer fine grain and seams from opaque scenery. Bump shades the surface. Parallax also shifts nearby texture detail with the viewpoint. Requires textures and shading."
                }
                Item::SurfaceStrength => {
                    "Adjust the depth of the surface detail. Zero restores the original texture and shading."
                }
                Item::Performance => {
                    "Chart CPU times and, where available, total GPU time for both views. Open F1 to freeze or clear the last 300 frames."
                }
                Item::Interpolation => {
                    "Smooth character poses, weapons, items and gameplay cameras between 60 Hz ticks. Adds up to one tick of display delay. Pause or step to see the current tick."
                }
                Item::StealthCamera => {
                    "Pan into and out of each hero’s stealth-kill shots. The game still uses the original camera for aiming and detection. Original and F8 keep the cuts."
                }
                Item::WaitAfterDeath => {
                    "Wait before Game Over after a local mission defeat. On Easy, answer the continue prompt first. Press Enter, Start or menu confirm to proceed."
                }
                Item::LiveDeathScene => {
                    "Let the stage, actors and effects run while you wait. The extra time does not affect a retry. Also enables Wait after death."
                }
                Item::MusicWhilePaused => {
                    "Keep mission music playing during offline F3, F1 and focus pauses. The in-game pause menu, movies and dialogue keep their own timing. Rewinding or loading restores the recorded track position."
                }
                Item::StealthChoice => {
                    "Choose the paired animation for a single stealth kill on level ground. The game still checks reach and cover and scores your approach. Airborne, uneven-ground and double kills keep their own motions."
                }
                Item::CircleAction => {
                    "PS2 layout uses the assignments in Kurenai Options. Crouch swaps Circle with the current crouch button. Block / grab moves the guard action to Circle. Menus keep the PS2 buttons."
                }
                Item::GuardControls => {
                    "With Circle set to Crouch, move block and grab to R1. This matters when you changed the PS2 layout in Options. The other button takes over R1’s old action."
                }
                Item::Sheathing => {
                    "Click the right stick or press H while standing, moving, guarding or crouched. Each hero can draw or stow their own weapon. A remote detonation takes priority. Attacks restore normal weapon use unless an unarmed option applies."
                }
                Item::UnarmedAttacks => {
                    "Use Rin’s three grounded strikes with either hero while weapons are stowed. Press Square to chain the attacks. Drawing restores the equipped moves. Stealth kills, jump attacks and special moves keep their own weapons."
                }
                Item::DoubleGuard => {
                    "With Draw / sheathe enabled, tap Guard twice quickly without other buttons. Follows the current PS2 guard binding and any Circle or R1 swap."
                }
                Item::GuardDraw => {
                    "Press Guard to draw while weapons are stowed. The normal blocking and grab controls still apply."
                }
                Item::UnarmedGuard => {
                    "Allow normal frontal blocks while weapons are stowed. Turning this off makes guarding without drawing leave the hero exposed."
                }
                Item::SheathedSpeed => {
                    "Adjust walking, running and lock-on movement while weapons are stowed. Jumps, rolls and attacks keep their usual speeds."
                }
                Item::SheathedVisibility => {
                    "Reduce guards’ direct sight range toward each hero who stows a weapon. Applies after Enemy sight distance."
                }
                Item::SheathedDamage => {
                    "Increase the health lost to hits while weapons are stowed. God mode still takes priority."
                }
                Item::SheathedOneHit => {
                    "A damaging hit while weapons are stowed costs all remaining health. God mode still protects the hero."
                }
                Item::StayUnarmed => {
                    "With Draw / sheathe enabled, Rin can keep a stowed weapon through front, overhead and uneven-ground single kills. This follows the chosen animation. Armed kills, double kills and Ayame keep normal weapon handling."
                }
                Item::StaySheathed => {
                    "Keep weapons stowed after a hit. With this off, the hero returns to normal weapon use after taking damage."
                }
                Item::CameraRelative => {
                    "Hold the right mouse button and drag to turn the gameplay camera or aim. Movement already follows the view. Uses the original PS2 stick response. Mouse sensitivity and both camera inversion settings also apply."
                }
                Item::MouseSensitivity => {
                    "Adjust mouse speed for actor orbit and the gameplay camera. When Mouse camera is on, higher settings reach the fastest PS2 stick speeds with less motion."
                }
                Item::AlignAim => {
                    "Turn toward your gameplay camera as you enter manual look, grapple or held item aim. Each hero uses their own view. Wall and crawl controls, quick throws and the starting pitch stay unchanged."
                }
                Item::BackSpecial => {
                    "Tilt the stick fully behind the hero and attack for the spin attack. Applies to Rin and Ayame with their usual weapons. Stealth kills and attacks on downed enemies keep priority."
                }
                Item::ReinforcementsPerCall => {
                    "A fleeing Coward or witness can call one group per alert after reaching cover. Each recruit must be out of sight and over 16.5 metres from both players. Set 0 to disable calls."
                }
                Item::RandomReinforcements => {
                    "Choose a group size from 1 up to the call count once a guard finds cover. Terrain and available slots can reduce the group."
                }
                Item::WitnessedKillReinforcements => {
                    "With Keep all enemies active, the closest patrol guard who sees a guard die in combat retreats to seek help. Recruits cannot call for help."
                }
                Item::ReinforcementLimit => {
                    "Stop calls at this many occupied enemy slots, including fallen guards. Unlimited allows 127 slots. Existing actors stay in the mission."
                }
                Item::BehaviorProfiles => {
                    "Change how ordinary guards on the starting roster patrol and fight. Bosses, animals, civilians, scripted conversations and later spawns keep their original AI. Saved separately for Kurenai."
                }
                Item::BehaviorCombat => {
                    "Coward retreats to seek help, Reckless closes in for an attack, Cautious waits for an opening and Flanker steps sideways. Watchman reacts to attacks, health and distance. Seeded mix assigns each guard a style."
                }
                Item::BehaviorShuriken => {
                    "Give Watchmen three extra shuriken for ranged attacks. Turning profiles off and on keeps the remaining stock. Saves and rewind restore it."
                }
                Item::BehaviorProgression => {
                    "Start using profiles at mission 6 on Easy, 4 on Normal or 2 on Hard. Alternate story paths use their shared mission number."
                }
                Item::BehaviorQuickTurns => {
                    "When Follow patrol is active, face the next destination immediately for a turn over 90 degrees. Turn this off to keep the original turning speed."
                }
                Item::BehaviorSeed => {
                    "Seeded mix uses the placement number, guard type and seed. Assignments leave the game's random sequence untouched."
                }
                Item::BehaviorIdle => {
                    "Follow the authored route, stand watch or turn toward the current player. Follow patrol uses a lookout when no route is available. Guard vision and hearing still apply."
                }
                Item::AnalogWalking => {
                    "Adjust free movement without changing attacks, lock-on, swimming or grabs. Hold Walk (Left Alt or left stick click by default) to walk at any tilt. Off restores the PS2 threshold."
                }
                Item::WalkThreshold => {
                    "How far to move either axis beyond the PS2 dead zone to start running. Lower values start running sooner. The original slowdown delay still applies."
                }
                Item::Bleeding => {
                    "Enemy attacks, shuriken and darts can cause a wound. Each hero has separate supplies and a countdown. Pausing and story scenes stop blood loss. Repeated hits refresh the duration. This setting is saved separately for Kurenai."
                }
                Item::BleedingDetails => {
                    "Show seconds remaining beside the red drop. Two dashes mean the wound lasts until treated. Use the item selector and Triangle or the Bandage shortcut."
                }
                Item::Bandages => {
                    "Edit the current practice player's bandages. In local co-op, choose a player above."
                }
                Item::UseBandage => {
                    "Treat the practice player on the next gameplay tick. Stand, run or crouch on the ground. You can also select a bandage with D-pad left or right and press Triangle, or use the Bandage shortcut."
                }
                Item::FallingLeaves => {
                    "Let red and gold leaves drift from autumn trees, land on fixed surfaces and fade. Both views use the same patches of branches. Original particles stay active."
                }
                Item::LeafDensity => {
                    "Set the amount of added autumn leaves from 0 to 200%. Zero keeps only the original leaves."
                }
                Item::FoliageDetail => {
                    "Give tagged Japanese stage grasses and leafy branches more volume. Botanical modes add folded leaves sampled from the original canopy textures. Collision and enemy sight stay unchanged."
                }
                Item::VegetationVariation => {
                    "Vary the shape and angle of tagged foliage clusters. Each placement keeps the same shape in both views. Trunks and roots stay fixed."
                }
                Item::BodyMotion => {
                    "Add movement to regions defined by a local Kurenai artwork pack. Enable Replacement artwork and load a pack with body rules. Breeze leaves these regions alone."
                }
                Item::HairMotion => {
                    "Add follow-through to the original hair joints on Rin, Ayame and other supported actors. Faces, body animation and hitboxes stay unchanged."
                }
                Item::ClothMotion => {
                    "Add follow-through to loose costume ties, sashes and cloth panels on supported models. The original character and stage cloth simulation keeps running."
                }
                Item::EquipmentMotion => {
                    "Move the ties on Rin’s hood and a hanging accessory on a story character. Weapons and rigid equipment stay on their original mounts."
                }
                Item::MotionStrength => {
                    "Scale the extra movement of each joint and cloth strip. Zero keeps the original PS2 pose, including its built-in motion."
                }
                Item::MotionResponse => {
                    "Adjust the pull towards the resting pose. 50% keeps the original stiffness. Higher values pull back harder."
                }
                Item::MotionWind => {
                    "Add a gentle breeze to enabled hair, cloth and accessories. Also carries optional autumn leaves when added rain and snow are off. Both cameras use the stage clock."
                }
                Item::Lighting => {
                    "Use lamps, flames and the manual sky light on opaque scenery. Time of day can run separately. Both require shading and leave the stealth rules unchanged."
                }
                Item::Shadows => {
                    "Let opaque scenery block direct sky light. Moving objects and actors do not cast sky shadows. PS2 character shadows are in Graphics. Lamp and flame shadows use their own limit."
                }
                Item::DirectionalIntensity => {
                    "Add a fixed directional light to scenery and water highlights. Requires shading and dynamic lighting. The sun / moon cycle overrides manual sky lighting."
                }
                Item::DirectionalRadius => {
                    "Distance in metres around each camera’s focus. Both players share one shadow map. Distant partners spread its pixels over a larger area."
                }
                Item::DirectionalResolution => {
                    "Pixels per side of the shared sky shadow map. Higher values sharpen the edge of shadows on scenery at a higher GPU cost."
                }
                Item::SkyTint => {
                    "Tint the remaining baked lighting towards blue. Requires shading and dynamic lighting. The cycle chooses its own ambient tint."
                }
                Item::TimeClock => {
                    "Give both views a shared sun and moon. This changes scenery, characters, distance fog and water glints. Outdoor stages with a sky dome also show the moving sky. Requires shading. Story scenes keep their original sky."
                }
                Item::TimeOfDay => {
                    "Set the time at mission start. Sunrise is at 06:00 and sunset at 18:00. Set time lapse to zero to hold this time."
                }
                Item::TimeSpeed => {
                    "Game minutes per second of stage time. Changing this recalculates the sky from mission start. Pause and rewind follow the stage clock."
                }
                Item::IndoorLighting => {
                    "Keep the original room shading under solid roofs, with the selected lamp lighting if enabled. Direct sky light can still enter through openings when shadows are on."
                }
                Item::DayRelighting => {
                    "Lighten the stage’s baked shadows in daylight while retaining the original vertex tints. Textures and gameplay visibility stay unchanged."
                }
                Item::FogTint => {
                    "Choose disc fog or a tint with image effects and fog enabled. The sun / moon cycle selects the fog color when active."
                }
                Item::FireLights => {
                    "Light scenery near tagged candles and torches as well as active effect lights, including explosions. Does not hide the flames."
                }
                Item::LampLights => {
                    "Include lanterns and other stage lamps on opaque scenery. Candles and torches use Fire / explosion lights."
                }
                Item::LightCount => {
                    "Allow up to 16 overlapping lights per region. Zero disables point lights on scenery. Shadowed lights have a separate budget."
                }
                Item::ShadowCount => {
                    "Up to eight nearby lights can cast shadows from opaque scenery. The movable light has priority, then the cameras take turns. Zero disables point-light shadows. Only the movable light also casts shadows from characters and weapons."
                }
                Item::LightResolution => {
                    "Maximum pixels per side of each shadow face. Distant lights use smaller maps. Choosing more than two shadowed lights lowers the maximum to limit memory."
                }
                Item::LightSourceSize => {
                    "Emitter radius in millimetres. Larger light sources soften shadows with distance from the blocker. Zero gives sharper shadows and saves GPU time."
                }
                Item::ShadowSoftness => {
                    "Set the shadow filter radius in texels. Zero uses bilinear filtering. Higher values smooth the edges."
                }
                Item::LightRadius => {
                    "Set the movable light radius. On scenery, 12 m also keeps each lamp’s original model search range. Other values scale that range proportionally. Fire ranges stay fixed."
                }
                Item::LightIntensity => {
                    "Set point light strength on scenery and movable light strength on models. At zero the movable light leaves both model light slots free."
                }
                Item::LightAmbient => {
                    "How much of the stage’s baked lighting remains outside the added lights. 100% preserves the original brightness there."
                }
                Item::HeatShimmer => {
                    "Distort the air above visible flames and lanterns. Requires shading, dynamic lighting and image finishing. Each view uses its own scene depth."
                }
                Item::FlameMotion => {
                    "Vary brightness and sway the shadow edges of flames and flickering lamps on scenery. Zero keeps the original flicker. The effect follows the stage clock."
                }
                Item::DebugLight => {
                    "Let the movable light compete for the two nearest lights on each model. With dynamic lighting and at least one shadow slot, characters and weapons also block this light on scenery. Stealth stays unchanged."
                }
                Item::ShadowPreview => {
                    "Temporarily light the practice player from above and show model and weapon shadows on scenery. Select again to restore your lighting. F8 and network play hide the preview."
                }
                Item::PlayerLight => {
                    "Place the movable light above and beside the practice player."
                }
                Item::FollowLight => {
                    "Move the light with the camera. Turn off to leave it at the current position."
                }
                Item::LightAxis(_) => {
                    "Move the light half a metre at a time. Negative Y is up. Moving it stops camera follow."
                }
                Item::LightMarkers => {
                    "Label stage and effect lights in both players’ rooms with their original radii. Also show the movable light."
                }
                Item::FocusLight => {
                    "Aim the free camera at the closest active stage or effect light and show source labels."
                }
                Item::Step => "Advance one 60 Hz update, then remain paused.",
                Item::SoundTriggers => {
                    "Cyan markers show stage sounds. Click or tap one to preview the resident sample. Orange rings show the horizontal range of noises guards can hear."
                }
                Item::Trail => {
                    "Trace the last 30 seconds of play. Gold follows player one and violet follows player two."
                }
                Item::RememberExperiment => {
                    "Remember God mode, Never noticed, armour and click tools across missions. These switches are shared by the games."
                }
                Item::RememberItems => {
                    "Restore edited supply counts for each Kurenai hero at the start of a local mission. Turning this off forgets remembered counts for all games."
                }
                Item::ReduceItemCounts => {
                    "Spend remembered stacks normally until retry. Turn off to keep the selected counts fixed."
                }
                Item::GodMode => {
                    "Prevent damage to both local players while retaining hit reactions. Item costs, falls into the void and scripted deaths still apply."
                }
                Item::Stealth => {
                    "Hide both players from ordinary enemy sight and noise checks. Direct hits, bodies and scripted events still affect guards."
                }
                Item::Armor => {
                    "Apply armour damage protection without changing outfits. Reset restores the original equipment."
                }
                Item::GiveItems => {
                    "Pack six compatible supplies for the selected player. Keeps the grappling hook and special items."
                }
                Item::ClearItems => {
                    "Remove editable supplies. Keeps the grappling hook, weapons, special items and campaign stock."
                }
                Item::Inventory(_) => {
                    "Edit a stack from 0 to 25. A bag holds seven types including the hook. Reset forgets the remembered count."
                }
                Item::ResetTweaks => {
                    "Return to original movement speed, sight, guard activation, attacks and armor. Disable practice tools. Keeps bags, skills and graphics."
                }
                Item::AttackAssist => {
                    "Favor a visible enemy directly ahead at the start of a forward combo swing. Track that enemy until the weapon becomes active or the target leaves reach. Reverse attacks and stealth kills keep normal targeting."
                }
                Item::IndependentAttacks => {
                    "Allow more than three enemies to pursue the players and remove the extra wait between chain or dart shots. Each enemy still uses its own attack timing."
                }
                Item::MultiTargetAttacks => {
                    "Allow either local player's melee swing to strike several characters in reach. The first target still determines the attacker's reaction. Items and stealth kills are unchanged."
                }
                Item::KeepEnemiesActive => {
                    "Let distant guards think and move beyond their usual range. Scripted holds still apply. Changes RNG and encounters."
                }
                Item::StrictCorpseSight => {
                    "Guards must see the animated body as well as its original discovery point. Covering the body with a wall or terrain can keep it hidden."
                }
                Item::QuickShurikenDodge => {
                    "Fighters with a quick sidestep use it instead of the sustained sidestep against aimed shuriken, as on Hard. Other items and the original aim and distance checks are unchanged."
                }
                Item::DetectionDamage => {
                    "A guard deals more damage each time they spot you again after returning to patrol and the stage calms down. Shared alarms alone do not count. Inspect actor shows that guard’s count and bonus. Turning this off clears all counts."
                }
                Item::DetectionDamageLimit => {
                    "Limit extra damage from that guard and their weapons. +100% doubles health loss. Zero clears all counts. Hit reactions and timing stay unchanged."
                }
                Item::SightDistance => {
                    "Scale Kurenai guard sight range. Facing, posture, difficulty and terrain still apply."
                }
                Item::Actor => {
                    "Choose an actor by ID, or click a body in the free camera to select it."
                }
                Item::ClickKill => {
                    "Click or tap an enemy body to defeat it. This can change mission objectives. Esc cancels."
                }
                Item::ClickTeleport => {
                    "Click or tap a stage surface to move the practice player. Esc cancels."
                }
                Item::KillActor => {
                    "Defeat an active enemy. The death sequence runs on the next game ticks and can affect mission objectives."
                }
                Item::Teleport => {
                    "Move the practice player to the target coordinates and reset their camera. This may trigger mission events."
                }
                Item::PlayerPosition => {
                    "Copy the practice player's coordinates to the destination."
                }
                Item::PickTeleport => {
                    "Move the practice player once. Click or tap a surface in either view."
                }
                Item::SnapFloor => {
                    "Check for an object floor or terrain starting one metre above the target."
                }
                Item::Target(_) => {
                    "Enter stage coordinates in centimetres. Smaller Y values are higher."
                }
                Item::FollowActor => {
                    "Orbit the selected actor with the mouse or right stick. Player controls stay active. F2 returns to the game camera."
                }
                Item::FollowDistance => {
                    "Set the orbit radius in tens of centimetres. Walls and the ground shorten the distance."
                }
                Item::Collision => {
                    "Show the ground height grid and object collision faces within 20 metres of the camera. Green marks gentle slopes, orange marks steep ground and blue marks object faces."
                }
                Item::Events => {
                    "Show nonzero event regions near the camera. Regions that extend vertically beyond the grid are clipped to 20 metres."
                }
                Item::Sight => {
                    "Show each active guard’s horizontal and vertical sight limits clipped by terrain and objects. Red means a clear view, blue marks a blocked ray and grey indicates an invisible target."
                }
                Item::SightStance => {
                    "Player follows the local hero in this view. Stand and Sneak preview the detection range for that stance while keeping the current pose, alert state and visibility rules."
                }
                Item::Hitboxes => "Cyan marks contact volumes. Amber shows active attack shapes.",
                Item::Labels => "Show each active actor’s ID, model and health.",
                Item::Patrols => {
                    "Show the active routes of loaded patrols, connecting walk and run destinations at ground height."
                }
                Item::Randomizer => {
                    "F7 opens a temporary solo run with seeded missions, protagonists, costumes, patrols and supplies. End the run to resume this session."
                }
                Item::Rewind => {
                    "Ctrl+F12 plays backward at 60 updates per second. F3 resumes at the selected point and discards later frames."
                }
                Item::LoadState => {
                    "Restore the current Kurenai campaign's selected slot and pause. F3 resumes play."
                }
                Item::SaveState => {
                    "Save this mission, including both players, audio and effects. The campaign progress file stays unchanged."
                }
                Item::MenuButtons => {
                    "Choose confirm and back in Kurenai and F1. With Cross / Triangle, Circle takes Triangle’s menu actions. Original Japanese artwork keeps its printed symbols."
                }
                Item::Vibration => {
                    "Allow controller feedback when vibration is also enabled in Kurenai's own options."
                }
                Item::FreeCamera => {
                    "Move with WASD and lift or lower with E and Q. Drag to look around. Turn on Always load all areas to see beyond the player’s room. The game keeps its original camera for the simulation."
                }
                Item::HideCinematicBars => {
                    "Hide the letterbox bars during Kurenai stealth kills and in-engine story scenes. Subtitles and HUD visibility stay unchanged."
                }
                Item::Upscale => {
                    "Apply Scale2x or Scale4x to disc textures in the scene. Replacement artwork takes priority. Higher scales use more video memory. F8 restores disc textures."
                }
                Item::AssetPack => {
                    "Use the installed HD pack or local artwork for scenery, models, skies and particle effects. Download the Kurenai pack on this page. The HUD keeps its disc images. F8 temporarily restores the original artwork."
                }
                Item::ReloadAssets => {
                    "Reload the installed Kurenai pack or local artwork. TENCHU_KURENAI_ASSET_PACK takes priority. The last working pack stays active if a file fails to load."
                }
                Item::Filtering => {
                    "PS2 keeps the game’s original sampling. Trilinear reduces shimmer on scenery and models. Anisotropic filtering keeps more detail at shallow angles. HUD, animated surfaces and screen effects keep their own sampling."
                }
                Item::Magnification => {
                    "Choose how nearby scenery and models look with Bilinear or higher. Crisp sharpens edges, Cubic smooths curves and Pixel shows individual texels. PS2 and F8 keep the original look."
                }
                Item::Antialiasing => {
                    "Smooth polygon edges during gameplay and in-engine scenes. Higher sample counts use more GPU memory. The HUD and menus keep their original sampling. F8 temporarily turns this off."
                }
                Item::Preset => {
                    "Select a shared visual preset. Kurenai applies motion smoothing, fog, textures, filtering, edge anti-aliasing, exposure, shading, character shadows, cinematic bars and high-definition text."
                }
                _ => fallback,
            };
        }
        if self == Self::Darkness {
            return match item {
                Item::MenuButtons => {
                    "Set confirm and back for F1 and the quick launcher. Choose A and B, B and A, or A and Y. The Xbox game's own Options menu controls gameplay buttons."
                }
                Item::SharpText => {
                    "Sharpen the disc fonts used for subtitles and menu text, plus health, Ki, item counts, mission times and scores. Keeps the original positioning and colors. F8 restores the original edges."
                }
                Item::DistantDoors => {
                    "Show loaded sliding doors outside the active area with the free camera, Always load all areas, extended fog distance or fog off. The panels follow the current opening. Locks, collision and room activation keep their original behavior."
                }
                Item::Rewind => {
                    "Ctrl+F12 plays the recording backward or pauses it. Seek in either direction. F3 resumes here and discards later frames."
                }
                Item::RewindHistory => {
                    "Retain up to 30 seconds of RFD missions and in-engine scenes. The oldest frames expire at the 512 MiB limit. Zero turns recording off."
                }
                Item::StateSlot => "Select one of five RFD state slots for this campaign.",
                Item::SaveState => {
                    "F11 saves the current RFD mission or in-engine cutscene, including both local players. Overwrites the selected slot."
                }
                Item::LoadState => {
                    "F12 restores a state from the same RFD build and pauses. Press F3 to resume. Keeps current graphics and leaves the campaign file alone."
                }
                Item::SubtitleLanguage => {
                    "Set dialogue subtitles during in-engine scenes. Changes take effect on the next game tick. Voices, prompts and movies keep their original language. Missing translations use the original line. Saved separately for RFD."
                }
                Item::WaitAfterDeath => {
                    "Wait before the game-over fade after a fatal defeat. On Easy, the continue prompt comes first. Press Enter, menu confirm or Start to proceed."
                }
                Item::LiveDeathScene => {
                    "Let the stage and effects run while you wait. The retry seed stays the same. Also turns on Wait after death."
                }
                Item::AssetPack => {
                    "Show HD materials and custom PNGs on matching Xbox textures. Unmatched images still come from the disc."
                }
                Item::ReloadAssets => {
                    "Reload the installed RFD pack or local artwork. TENCHU_RFD_ASSET_PACK takes priority. A failed reload keeps the last good images."
                }
                Item::Upscale => {
                    "Use Scale2x or Scale4x on static textures from the disc. Movies and camera captures keep their original sampling. Larger textures use more video memory."
                }
                Item::GrappleDetail => {
                    "Draw a braided rope along the original cable points and refine the grappling hook from your disc. The retrieving hook also uses the detailed rope. Timing and collision stay unchanged."
                }
                Item::HeroModels => {
                    "Use two passes of curved subdivision on the player characters in both views. Keeps the original joint weights, textures and hitboxes. Overrides Character surfaces and Character contours for players."
                }
                Item::CharacterRefinement => {
                    "Add detail to visible characters with one or two passes of subdivision. Keeps open seams and changes in joint weights fixed."
                }
                Item::ModelDetail => {
                    "Curve character silhouettes using the surrounding surface angles. High-detail heroes takes priority on the player models."
                }
                Item::SmoothModels => {
                    "Blend character normals across smooth surfaces while keeping sharp edges. Applies to Xbox lighting and dynamic lights."
                }
                Item::Randomizer => {
                    "Start a separate seeded RFD mission. F7 opens the same editor. Ending the run resumes the previous session."
                }
                Item::Vibration => {
                    "Enable motor output. Each player also needs vibration enabled in the Xbox controls menu for gameplay pulses."
                }
                Item::VibrationIntensity => {
                    "Scale every pulse from 0 to 200%. The action levels below are saved separately for RFD. At 100% the game uses the original motor strength."
                }
                Item::EnemyExecutions => {
                    "Chance for an eligible guard to execute you when starting a melee attack from behind. The guard must face you on level ground with no wall between you. Off by default. God mode and Stealth prevent executions."
                }
                Item::ExecutionRange => {
                    "Adjust reach from 25% to 500% of the Xbox stealth range. Guards still choose when to attack using their usual AI."
                }
                Item::ExecutionPolearmDemon => {
                    "Allow guards with polearms to execute you under the same conditions as sword guards."
                }
                Item::ExecutionVariants => {
                    "Use the rear pair or choose among the four grounded pairs using gameplay randomness. The guard must still attack from behind."
                }
                Item::ExecutionAnimations => {
                    "Match the player’s current fighting style or select another hero’s paired animations from your RFD disc. A new selection loads when the mission starts."
                }
                Item::ExecutionDecapitation => {
                    "Chance of a head cut at the impact in a rear execution. Other variants keep the head attached. Combat deaths use the separate settings in Persistent Effects."
                }
                Item::Dismemberment => {
                    "On a fatal hit, ordinary human enemies can lose a forearm or lose their head to a diving attack. Uses gameplay randomness. Scripted stealth kills use the separate chances above."
                }
                Item::SeverDive => {
                    "Chance of a head cut on a fatal diving attack. If the head stays attached, the game checks the forearm chance."
                }
                Item::SeverArms => {
                    "Chance of a forearm cut on a fatal combat hit. Requires enemy dismemberment."
                }
                Item::SeverSide | Item::PlayerSeverSide => {
                    "When a forearm separates, 0% always picks the left and 100% always picks the right."
                }
                Item::PlayerDismemberment => {
                    "Allow a fatal combat hit to remove the player’s head or forearm. Applies to both players and leaves health and damage unchanged."
                }
                Item::PlayerSeverHead => {
                    "Chance of losing the head on a fatal combat hit, checked before the forearm chance."
                }
                Item::PlayerSeverArms => {
                    "Chance of losing a forearm on a fatal combat hit if the head stays attached."
                }
                Item::HeadRest => {
                    "Select the resting angle after the last bounce for optional combat head cuts. Tumbled pose keeps the Xbox orientation."
                }
                Item::SeveredStyle => {
                    "Choose the look of the extra sprays on both ends of a cut. Original uses the Xbox texture. Original HD smooths its edges. Modern uses soft droplets."
                }
                Item::SeveredBlood => {
                    "Adjust how much blood sprays from the body and detached part. This leaves the game's chance of dismemberment unchanged."
                }
                Item::SeveredSeconds => {
                    "Set how long both wounds bleed after a separation. Zero disables the extra sprays."
                }
                Item::BloodPreset => {
                    "Choose the original Xbox appearance, a softer Modern style or Exaggerated blood. Changes shared blood settings across titles. Gameplay and dismemberment stay unchanged."
                }
                Item::BloodHit => {
                    "Change blood sprayed by a cut, including streams that follow a moving joint. Original HD smooths the Xbox texture. Modern adds a softer center."
                }
                Item::BloodGround => {
                    "Control the marks a cut leaves on walls and floors. Original HD smooths the Xbox texture. Modern uses the selected ground blood color."
                }
                Item::BloodDeath => {
                    "Change the expanding pools that form as enemies die. Modern uses the selected ground blood color."
                }
                Item::BloodDeathSize => {
                    "Scale each expanding patch of a death pool around its center. Existing pools update immediately."
                }
                Item::DeathGush => {
                    "Add upward bursts starting with the first cut after a fatal hit. Requires a death pool style. Player death pool also enables bursts for players."
                }
                Item::BloodWeapons => {
                    "Follow the game's blood effects on player and enemy weapons. Wet blades shed drops during swings. Clear blood removes the coatings."
                }
                Item::Gunfire => {
                    "Replace gunfire sprites with directional muzzle flashes, smoke and sparks along the original trajectories. Dynamic lighting illuminates nearby surfaces when the gun fires."
                }
                Item::ContactSplashes => {
                    "Replace water sprites with droplets and expanding rings when someone wades or lands in water. Splashes leave fading marks on nearby ground."
                }
                Item::HairMotion => {
                    "Let Rikimaru’s and Ayame’s hair react to head movement and breeze. Faces and aiming stay fixed."
                }
                Item::ClothMotion => {
                    "Add movement to the ties behind Rikimaru’s head, Ayame’s sash and Tesshu’s sleeves."
                }
                Item::EquipmentMotion => {
                    "Add a little movement to Rikimaru’s back gear and Ayame’s pouch. Weapon contacts stay fixed."
                }
                Item::BodyMotion => {
                    "Enable small local deformations defined by an RFD artwork pack. Requires a body region in pack.json and Replacement artwork. Disc models have no body regions by default."
                }
                Item::MotionStrength => {
                    "Scale how far the enabled regions can move. Zero restores the original surfaces."
                }
                Item::MotionResponse => {
                    "Raise the spring stiffness for a quicker return to the animated pose."
                }
                Item::MotionWind => {
                    "Bend vegetation and add a gentle force to enabled hair, cloth and equipment. Also directs falling leaves and petals when it isn't raining or snowing."
                }
                Item::FoliageDetail => {
                    "Give foliage and grass depth on stage models. Botanical modes add folded leaves sampled from the original textures."
                }
                Item::VegetationVariation => {
                    "Vary the shape of tree branches and shrubs using their stage positions. The bases stay fixed."
                }
                Item::FallingLeaves => {
                    "Let petals drift off the blossoms at Echigoya and autumn leaves fall at Buddha Temple. They follow the wind and settle on surfaces."
                }
                Item::LeafDensity => {
                    "Adjust the amount of falling petals and leaves. Zero stops new ones from falling."
                }
                Item::ContactScatter => {
                    "Kick up snow on the Bamboo Forest floor and where snow has accumulated. Walking, running and landing also disturb fallen leaves, petals and rain puddles."
                }
                Item::ContactSparks => {
                    "Add a flash and moving sparks to blocked strikes and projectile impacts. Dynamic lighting lets the sparks illuminate nearby surfaces."
                }
                Item::SparkDensity => {
                    "Adjust the number of extra sparks from 0 to 300%. Zero keeps the original Xbox effect."
                }
                Item::WeaponReflections => {
                    "Reflect the sky and nearby lights on metal blade materials. Adjust from 0 to 200%. With dynamic lighting, shadows block highlights."
                }
                Item::WeaponBloodMetalOnly => {
                    "Use only the blade material on weapons with separate blade and handle textures. Other weapons use the entire striking mesh."
                }
                Item::BloodRetain => {
                    "Keep Original or Original HD marks and pools after the Xbox game reuses their slots. The oldest stains go first when either limit is reached."
                }
                Item::BloodPlayerDeath => {
                    "Start a pool beneath a fallen player during the death animation, before the game switches scenes. Applies to both players in split screen."
                }
                Item::BloodConform => {
                    "Fit retained Xbox marks to nearby floors and walls. Off keeps their original corners. Changing this clears older marks."
                }
                Item::BloodFadeSeconds => {
                    "Set how long Original and Original HD marks fade after landing, or pools after growing. Zero keeps Xbox timing. Retain original blood overrides the fade. Modern stains persist."
                }
                Item::BloodWaterSeconds => {
                    "Spread blood on water and let it dissolve over 1–30 seconds. Source effect keeps the Xbox marks. Changing the duration clears existing clouds."
                }
                Item::BloodWaterFlow => {
                    "Follow the direction of scrolling river textures. At 0% or on still pools, blood spreads in place."
                }
                Item::BloodyFootprints => {
                    "Characters who step in retained blood leave prints that fade over eight steps. Prints share the stain and memory limits."
                }
                Item::CorpseSmears => {
                    "Moving fallen bodies through retained blood leaves short smears on the floor. Smears share the stain limits."
                }
                Item::ClearBlood => {
                    "Remove retained marks, pools, trails and blood in water. Xbox effects keep their original timing."
                }
                Item::BloodAmount => {
                    "Adjust the opacity of cut sprays, surface marks and pools. Zero hides these effects. The game keeps updating them."
                }
                Item::Weather => {
                    "Original keeps the Xbox weather. Other modes replace the weather you see and hear. Mission scripts, collision and random choices stay unchanged."
                }
                Item::BakedSnowFootprints => {
                    "Use the snow material from Bamboo Forest for additional tracks, including in Original weather. Requires Snow footprints. Modern High and Ultra enable this."
                }
                Item::Footprints => {
                    "Leave tracks where a player or visible humanoid steps in snow. Fresh snow gradually covers them."
                }
                Item::RainVolume => {
                    "Stereo rainfall in Rain and Rainstorm follows the amount of rain and becomes quieter when player one is under cover."
                }
                Item::WeatherDistance => {
                    "Control how far rain and snow appear around each player. The particle budget is shared between near and distant precipitation in each view."
                }
                Item::MusicWhilePaused => {
                    "Keep looping mission music playing during F3, F4, F1 and focus pauses. Sound effects, cutscenes, the launcher and the Xbox pause menu stay paused."
                }
                Item::LightAxis(0) => "Arrows move the light 50 stage units at a time.",
                Item::LightRadius => {
                    "Each step is 100 Xbox stage units for the movable light. Lamps scale with the setting. Flame and effect ranges come from the game."
                }
                Item::RfdStencilShadows => {
                    "Show the Xbox game's original actor shadows, directed downward and away from nearby lights. They also work indoors. Modern presets keep them enabled; independent of modern cast shadows."
                }
                Item::Shadows => {
                    "Cast shadows from the stage, characters and weapons submitted by the game. Scenery outside both cameras can be missing."
                }
                Item::LampLights => {
                    "Add light from the room's active point lights. Guard detection and the game's own model lighting stay unchanged."
                }
                Item::FireLights => {
                    "Include flames, candles and transient effects from the Xbox light list."
                }
                Item::LightMarkers => {
                    "Label active sources and shadow candidates. With dynamic lighting off, show the loaded sources for inspection."
                }
                Item::FocusLight => {
                    "Move the first camera next to the nearest room light in view and show source labels. If none are in view, use the nearest loaded light. Enable Always load all areas on the Camera page to see distant rooms."
                }
                Item::ShadowPreview => {
                    "Light the player with a movable light and low ambient. Turns off Xbox stencil shadows to isolate modern cast shadows."
                }
                Item::FlameMotion => {
                    "Control extra flicker and shadow motion on flame and candle lights. The original flame animation still runs at zero."
                }
                Item::Bleeding => {
                    "Melee and piercing hits can start bleeding. Further wounds refresh the timer. Each player has separate wounds and supplies. Saved separately for RFD."
                }
                Item::BleedingDetails => {
                    "Show blood loss, remaining time and bandage stock. With details off, a blood drop marks an active wound."
                }
                Item::BandageLoadout => {
                    "Set starting bandages per player. Cycle past the last item to select them. Bandages leave all seven Xbox bag slots available."
                }
                Item::UseBandage => {
                    "Treat player one on the next gameplay tick. Each player can select bandages and press Use item, or quick-use a bandage with the Controls binding (B on keyboard). Treatment requires free movement on the ground."
                }
                Item::Bandages => {
                    "Set player one’s stock for this mission. Enable Player bleeding first."
                }
                Item::ReinforcementsPerCall => {
                    "Let a fleeing guard call up to this many allies once per alert. Recruits need clear ground hidden from both players and cannot call others. Set to zero to disable calls."
                }
                Item::RandomReinforcements => {
                    "Pick between one and the selected maximum for each call. Zero still disables calls."
                }
                Item::WitnessedKillReinforcements => {
                    "With Keep enemies active on, the nearest patrol guard who sees another guard die in combat retreats to call for help. Stealth kills do not trigger calls."
                }
                Item::ReinforcementLimit => {
                    "Stop reinforcements at this many occupied enemy slots, including fallen enemies. Unlimited uses all 128 Xbox slots. Existing actors stay in the mission."
                }
                Item::BehaviorProfiles => {
                    "Use optional combat and patrol decisions for ordinary guards. Bosses, civilians, scripted spawns and story scenes keep their original behavior. Saved separately for RFD."
                }
                Item::BehaviorCombat => {
                    "Coward retreats to call for help. Reckless closes in and attacks. Cautious waits for openings. Flanker circles before attacking. Watchman adapts to health, incoming attacks and distance. Seeded mix assigns one style per guard."
                }
                Item::BehaviorIdle => {
                    "Original keeps each guard’s assigned behavior. Follow patrol uses the guard’s route when available. Guards without a route stand watch. Trace player periodically turns a guard toward you."
                }
                Item::BehaviorQuickTurns => {
                    "Allow guards set to Follow patrol to turn immediately toward the first point when they reverse at the start of a loop."
                }
                Item::BehaviorShuriken => {
                    "Give each Watchman with an item action three shuriken for this mission. Guards can throw one every two seconds at medium range. Changing profiles keeps the remaining stock."
                }
                Item::BehaviorProgression => {
                    "Apply profiles from mission 6 on Easy, 4 on Normal or 2 on Hard, following the selected character’s mission order."
                }
                Item::BehaviorSeed => {
                    "Seeded mix uses this number, placement slot and character type. Changing the assignment leaves the game’s random stream untouched."
                }
                Item::ActorCombat => {
                    "Set this guard’s combat behavior, or choose Follow global to use the combat profile. R clears the override."
                }
                Item::ActorIdle => {
                    "Set this guard’s undetected behavior. Follow global uses the idle profile. R clears the override."
                }
                Item::IndependentAttacks => {
                    "Let more than three enemies engage each player at once. Each attacker keeps their own timing and range. Saved separately for RFD."
                }
                Item::QuickShurikenDodge => {
                    "When you aim a shuriken, a guard with a clear view and a free sidestep can dodge immediately. Each guard gets one quick dodge per second. Regular reactions still apply. Saved separately for RFD."
                }
                Item::MultiTargetAttacks => {
                    "Each new melee swing can hit several enemies, once per enemy in each attack window. The first contact still controls the player’s reaction. Blocking, terrain, reach, items and enemy attacks keep their normal rules. Saved separately for RFD."
                }
                Item::AttackAssist => {
                    "Turn toward a nearby opponent in front during the wind-up of a forward combo. Prefer an opponent directly ahead with a clear path and keep the same opponent while in range. Reverse attacks, stealth kills, reach and damage stay unchanged. Saved separately for RFD."
                }
                Item::DetectionDamage => {
                    "The first detection does normal damage. This guard deals more health damage each time they spot a player again after the guard and stage calm down. Shared alarms alone do not count. Inspect actor shows the count and bonus. Turning this off clears all counts. Saved separately for RFD."
                }
                Item::DetectionDamageLimit => {
                    "Cap the extra damage from direct hits and weapons credited to each guard. +100% doubles health loss. Zero turns this off and clears the counts. Attack timing and knockback stay unchanged."
                }
                Item::StrictCorpseSight => {
                    "Guards must also see the body's animated position before raising the alarm. Walls and terrain can block the view. Off keeps the original Xbox check. This setting is saved separately for RFD."
                }
                Item::CircleAction => {
                    "Choose what B (Shift / Circle) does during play. Xbox layout uses the game's own controls. Crouch swaps B with the current crouch binding, usually Left trigger. Block / grab puts guard and grab on B. Menus keep their usual buttons."
                }
                Item::GuardControls => {
                    "Swap block and grab with Xbox Black (RB / R1 by default) during gameplay. On the standard layout B cycles items, Left trigger still crouches and B still cancels menus. Choose Crouch above to crouch with B instead."
                }
                Item::CameraRelative => {
                    "In single-player, rotate the view with the right stick or hold the right mouse button and drag. Movement follows the view. Use the middle mouse button to recenter, or click the right stick when Draw / sheathe is off. Aiming, peeking and special shots use the Xbox camera."
                }
                Item::AlignAim => {
                    "When orbit controls are on, turn toward the view as you enter manual look, grapple or item aim. Turn this off to aim from the hero's current heading."
                }
                Item::RecenterOrbit => {
                    "Face the same way as the player or followed actor. Use the middle mouse button or, when Draw / sheathe is off, click the right stick to recenter during play."
                }
                Item::Sheathing => {
                    "Press H or click Right thumb while standing, moving, guarding or crouching to hide or draw both weapons. Ground attacks draw them unless Unarmed attacks is active. A pinwheel that detonates takes priority. Use the middle mouse button to recenter the orbit camera while this is enabled."
                }
                Item::UnarmedAttacks => {
                    "Enable Draw / sheathe and this option before loading a mission or local match. Stow weapons and tap X repeatedly to use Tesshu’s punches. Hold the last press to charge. Draw to return to the selected moveset. Aerial and stealth attacks still draw."
                }
                Item::GuardDraw => {
                    "Press Guard while standing, moving or crouching to draw stowed weapons. Follows the current Guard binding. When this is off, Allow unarmed blocking controls defense while stowed."
                }
                Item::UnarmedGuard => {
                    "Keep the normal frontal guard check when weapons are stowed. Turn this off to dodge without blocking. The normal checks for attack type, guard strength and counters still apply."
                }
                Item::DoubleGuard => {
                    "With Draw / sheathe enabled, tap Guard twice quickly with no other buttons held. Follows the current guard binding, including Black when it replaces B."
                }
                Item::SheathedSpeed => {
                    "Scale walking, running and lock-on steps while weapons are stowed. Leaves jumps and attacks unchanged."
                }
                Item::SheathedVisibility => {
                    "Scale how far guards see the player with weapons stowed. Applies separately to each player, after the general sight setting."
                }
                Item::SheathedDamage => {
                    "Scale incoming attack damage while weapons are stowed. God mode still protects the player."
                }
                Item::SheathedOneHit => {
                    "A damaging hit while weapons are stowed takes all remaining health. God mode still protects the player."
                }
                Item::StaySheathed => {
                    "Leave weapons stowed after taking damage. Use the separate Unarmed attacks option to fight without drawing."
                }
                Item::BackSpecial => {
                    "Hold the stick fully back relative to your hero and attack to use the Xbox reverse strike without holding Right trigger. Applies to the standard ground combos of Rikimaru, Ayame and Tesshu. Crouching, jumps and special weapons keep their normal moves."
                }
                Item::AnalogWalking => {
                    "Choose the walk and run cutoff for free movement. Hold Left thumb (Left Alt by default) to walk at any tilt. Off uses the Xbox cutoff. This setting is saved separately for RFD."
                }
                Item::WalkThreshold => {
                    "Set how far to tilt the stick past the Xbox dead zone to start running. Lower values start a run sooner. This keeps the original turn, slowdown, attack and grab rules."
                }
                Item::GameplayPreset => {
                    "In a mission, apply guard activation, sight, cutscene speed and practice tools together. Presets restore normal simulation speed, Xbox movement and controls, melee assist, multi-target attacks, corpse visibility, detection damage and decapitation chances. They also turn off armour protection. Equipment and graphics stay unchanged."
                }
                Item::Reset => {
                    "Reset saved preferences for all games, player overrides and debug tools. Keep the current mission, inventory, equipped armour, actor edits and campaign saves. Randomized runs keep their rolled sight and guard activation rules."
                }
                Item::ResetTweaks => {
                    "Restore normal simulation speed, cutscene speed, guard activation, sight, Xbox movement and controls, melee assist, multi-target attacks, corpse visibility, detection damage and decapitation chances. Turn off God mode, Never noticed and click tools. Keep armour, inventory and graphics."
                }
                Item::Sight => {
                    "Show each guard’s horizontal sight bounds. Select a guard to see its last check in green for visible, red for blocked or grey for a rejected target. Inspect actor shows the reason."
                }
                Item::SightStance => {
                    "Player uses the last observed target stance. Stand and Sneak preview the same guard’s range with a different stance and hide the recorded sight line."
                }
                Item::Patrols => "Show guards' current route destinations and home points.",
                Item::SoundTriggers => {
                    "Show river, hive, waterfall and scripted sound locations. Close F1 and click or tap a cyan marker to preview its sound, even when paused. Click again to hear an alternate voice where available. Turn off the overlay to stop."
                }
                Item::Events => {
                    "Show scene regions on the current map, with the current scene in gold and other scenes in blue. Signals, height, stance and facing can also affect activation. Room zero and scenes without a location have no outline."
                }
                Item::Collision => {
                    "Show nearby ground in teal and steep edges in orange. Object floors are blue, walls are gold and ceilings are purple. Each player sees their current floor."
                }
                Item::CollisionOnly => {
                    "Hide the scene to inspect solid ground and object faces. Photo mode restores the scene."
                }
                Item::Xray => {
                    "Draw the stage collision overlay through walls. Actor guides already show through scenery."
                }
                Item::Hitboxes => {
                    "Show the collision cylinders of players and active mission actors, including those behind walls."
                }
                Item::Trail => "Trace player one's path across the last 600 recorded positions.",
                Item::FreeCamera => {
                    "F2 releases the first camera. Move with WASD, Q and E, hold Shift for speed, and drag with the right mouse button to look. Enable Always load all areas to see scenery beyond the player’s room."
                }
                Item::Actor => {
                    "Select either player or a loaded mission actor. Use left and right to cycle or click an actor with the free camera."
                }
                Item::KillActor => {
                    "Force the selected NPC into its defeat action. This may advance objectives. Actors in paired actions and events cannot be edited."
                }
                Item::Teleport => {
                    "Move player one to the destination. Turn on floor snapping to search below the point starting 1,000 units above it."
                }
                Item::InspectActor => {
                    "Show position, health, action timer, animation frame, event index, alert level and flags. Shared means the actor uses a partner’s animations."
                }
                Item::RememberExperiment => {
                    "Carry God mode, Never noticed, armour protection and click tools to the next mission. These preferences are shared across games."
                }
                Item::RememberItems => {
                    "Restore edited counts each mission. Each game keeps its own list. Turning this off forgets every list and keeps your current bag."
                }
                Item::GodMode => {
                    "Prevent combat damage to both local players. Reactions, item costs and scripted deaths still run."
                }
                Item::Armor => {
                    "Apply Xbox armour protection to incoming attacks. Reset to use the armour equipped at mission start. Leaves your stock and outfit alone."
                }
                Item::Stealth => {
                    "Suppress guard sight and noise alerts. Scripted scenes and direct hits still run."
                }
                Item::GiveItems => {
                    "Pack healing potions, shuriken, caltrops, smoke bombs, poisoned rice and fire arrows for player one. Keep the hook and special mission items."
                }
                Item::ClearItems => {
                    "Remove editable consumables from the first player. Keep the grappling hook, weapons and special mission items."
                }
                Item::Inventory(_) => {
                    "Edit player one's bag. Use zero to remove a stack. The bag fits seven types including the hook and holds up to 25 per stack. Reset forgets this override."
                }
                Item::SightDistance => {
                    "Scale the Xbox enemy sight test. Guard facing, player stance, light and obstructions still apply."
                }
                Item::KeepEnemiesActive => {
                    "Run distant guards' movement and behavior outside the usual area and range limits. Scripted deactivation still applies."
                }
                Item::Interpolation => {
                    "Smooth character poses, weapons and gameplay cameras between 60 Hz ticks. Adds up to one tick of display delay. Pausing or stepping shows the current tick."
                }
                Item::StealthCamera => {
                    "In solo missions, pan into and out of stealth kills over twelve ticks. Uses the game's chosen shots. Modern presets enable this. Original and Retro keep the Xbox cuts."
                }
                Item::HideCinematicBars => {
                    "Hide the two Xbox letterbox rectangles during in-engine cinematics. Movies, fades, subtitles and camera framing are unchanged."
                }
                Item::Vsync => "Display pacing only. The Xbox game updates at 60 Hz.",
                Item::SurfaceDetail => {
                    "Infer grain and seams from opaque stage textures on your disc. Bump adds crevice shading and reacts to dynamic lights. Parallax also shifts nearby texture detail with the view."
                }
                Item::SurfaceStrength => {
                    "Scale surface depth. At zero, keep the original texture and shading."
                }
                Item::Filtering => {
                    "Xbox keeps the game's per-material filters. Higher levels override filtering on 3D geometry. Menus and HUD keep their original sampling."
                }
                _ => fallback,
            };
        }
        if self == Self::Tenchu2
            && item == Item::VibrationAction(tenchu_core::effects::RumbleAction::HeavyLanding)
        {
            "Native T2's landing pulse after an aerial attack. Ordinary jumps and flips do not request vibration."
        } else if self == Self::Tenchu2
            && item == Item::VibrationAction(tenchu_core::effects::RumbleAction::Knockdown)
        {
            "Native T2's knockback, ground impact and damaging-fall pulses."
        } else if self == Self::Tenchu2
            && item == Item::VibrationAction(tenchu_core::effects::RumbleAction::TargetHit)
        {
            "Native T2's pulses when hitting animals or breakable scenery."
        } else if self == Self::Tenchu2 && item == Item::MenuButtons {
            "Choose Cross / Circle, Circle / Cross, or Cross / Triangle for confirm / back in F1, mission selection, results and retry/death prompts. Equipment uses confirm to add and back to remove; Start/Enter begins. Physical menu buttons ignore gameplay remapping. Enter/Esc keep their keyboard actions; gameplay and cutscene skip buttons retain their source controls."
        } else if self == Self::Tenchu2 && item == Item::CircleAction {
            "Default keeps native T2 controls for every model and moveset: Circle holds the guard stance, directions dodge, and R1 crouches. While settled against a wall, Circle plus a direction rolls away. By default, stowed weapons retain the stance and dodges but cannot block hits; enable Allow unarmed blocking to block frontal melee without drawing. Crouch explicitly swaps Circle and R1. Rebind physical buttons under Controls."
        } else if self == Self::Tenchu2 && item == Item::AnalogWalking {
            "GAMEPLAY EDIT: lightly tilt the movement stick or hold the rebindable Walk modifier to use T2's original ninja/kunoichi walking cycle. Full tilt runs. Classic controls walk forward; camera-relative controls walk in any direction. Weapons, attacks, crouching, swimming and collision keep their native rules. Off restores the selected moveset's running clips."
        } else if self == Self::Tenchu2 && item == Item::WalkThreshold {
            "Stick travel after the circular deadzone. Below this walks, above it runs, with a small margin to prevent jitter. The Walk modifier always walks. Original T2 ninja/kunoichi speeds are 38/31 units per tick. No extra sight or damage bonus."
        } else if self == Self::Tenchu2 && item == Item::DoubleGuard {
            "With Draw / sheathe weapons enabled, tap Guard twice alone to draw while standing, including with an unarmed style. Uses the current Guard binding. T2's original double tap to stow keeps its character and story restrictions."
        } else if self == Self::Tenchu2 && item == Item::Sheathing {
            "GAMEPLAY EDIT: press Draw / sheathe (H by default; rebind under Controls) to play the active moveset's native draw/stow transition and weapon sounds. Available in grounded free stances; cannot cancel attacks, injuries, jumps or scripts. Enables the sheathed speed, detection and damage options. Off removes these edits and leaves T2's current weapon state and original controls intact."
        } else if self == Self::Tenchu2
            && matches!(
                item,
                Item::SheathedSpeed
                    | Item::SheathedVisibility
                    | Item::SheathedDamage
                    | Item::SheathedOneHit
            )
        {
            match item {
                Item::SheathedSpeed => {
                    "With Draw / sheathe enabled and the weapon stowed, scale forward/backward running and optional walking. 100% keeps source speed. Turning, crouching, dodges, jumps, attacks and collision rules are unchanged."
                }
                Item::SheathedVisibility => {
                    "With Draw / sheathe enabled and the weapon stowed, scale direct player sight distances, including guards approaching bait. Stacks with enemy sight-distance settings. Shared alerts, corpse sight and line-of-sight rules are unchanged."
                }
                Item::SheathedDamage => {
                    "With Draw / sheathe enabled and the weapon stowed, multiply health damage from melee and item/projectile hits. 100% keeps source damage. Recoil, falling and ongoing poison retain their original rules; God mode still protects you."
                }
                _ => {
                    "With Draw / sheathe enabled and the weapon stowed, any damaging melee or item/projectile hit is fatal. Replaces the damage multiplier; God mode and resurrection items retain their original rules."
                }
            }
        } else if self == Self::Tenchu2 && item == Item::Dismemberment {
            "GAMEPLAY EDIT: adapts the optional Stealth Assassins head/forearm rules to T2's skeleton and terrain. Rear stealth kills roll at their first authored blood event; combat deaths roll during recovery. Excludes bosses and animals. Changes gameplay RNG; off by default."
        } else if self == Self::Tenchu2 && item == Item::SeverStealth {
            "Chance at the first source blood event in a rear stealth kill. Default 4%. The four extra native T2 execution options below have independent chances and default to 0%."
        } else if self == Self::Tenchu2 && item == Item::SaExecutionScene {
            "Restore Kagami's Toda execution from your connected European T2 disc: source head, body, blood, fire and throw tracks, English audio and original scene timing. Connect the EU disc through F6 or --tenchu2 before starting native JP play; a missing EU disc keeps the Japanese scene. Also restores Kataoka's execution in imported T1 Mission 5. Enable before the scene starts."
        } else if self == Self::Tenchu2 && item == Item::UnarmedAttacks {
            "GAMEPLAY EDIT: with Draw / sheathe enabled and weapons stowed, use the selected grounded punches/kicks and combos. Draw explicitly to use your armed moveset. Existing weapons, voices and source stealth kills are retained. Disabling lets the active attack finish. Off by default."
        } else if self == Self::Tenchu2 && item == Item::UnarmedStyle {
            "Tatsumaru and Wang Xiaohai use the current Japanese T2 disc, including its original hit frames and striking limbs. Onikage uses your connected Gaisen disc. The style changes after the active attack finishes; your armed moveset is retained."
        } else if self == Self::Tenchu2 && item == Item::CameraRelative {
            "Camera-relative movement with full left-stick direction. Right stick / held right mouse orbits; click right stick to recenter. Attack + direction keeps the current facing for directional attacks. By default Circle guards and R1 crouches; Shift / Circle action can change this. Ledges, walls, underwater swimming and item aiming keep their original controls. Off restores classic controls."
        } else if self == Self::Tenchu2 && item == Item::BlobShadows {
            "T2's original ground shadow beneath living characters, shaped by their native foot contacts and floor heights. Also works on imported T1 stages and follows the authored rules in cutscenes. Separate from dynamic model shadows; changes drawing only."
        } else if self == Self::Tenchu2 && item == Item::BehaviorProfiles {
            "GAMEPLAY EDIT: optional decisions for ordinary native guards, including on imported T1 stages. Bosses, story actors, civilians, animals and mission targets retain their native AI. Original AI is the default; native perception, attack motions, damage and collision remain."
        } else if self == Self::Tenchu2 && item == Item::BehaviorCombat {
            "Coward retreats and can call one reinforcement group per alert after reaching cover. Reckless closes in and attacks; Cautious retreats and waits for openings; Flanker uses available native sidesteps; Watchman adapts to health, distance and the target's attacks. Native weapon reach and combo frames apply. Profiles request no combat items; original injury cures remain."
        } else if self == Self::Tenchu2 && item == Item::BehaviorIdle {
            "Keep the authored routine, follow an existing T2 patrol route (look out if none), look around from one spot, or turn toward the player. Sleeping, bait investigation and scripted actions retain their native behavior."
        } else if self == Self::Tenchu2 && item == Item::BehaviorProgression {
            "Start applying profiles at Mission 6 on Easy, 4 on Normal or 2 on Hard in the current protagonist's campaign. Imported T1 stages use their original mission order. Off applies profiles from the start."
        } else if self == Self::Tenchu2 && item == Item::ReinforcementsPerCall {
            "Optional aid for Coward profiles and witnessed kills: one group per placed guard per alert, only beyond 16,500 units and behind terrain cover. Recruits use the caller's native guard type and cannot call more guards. 0 disables aid. Original T2 has no reinforcement caller."
        } else if self == Self::Tenchu2 && item == Item::RandomReinforcements {
            "Choose between 1 and Guards per reinforcement call for each successful optional aid request. Off uses the fixed count; 0 still disables aid. Calls respect cover and capacity."
        } else if self == Self::Tenchu2 && item == Item::WitnessedKillReinforcements {
            "With Keep all enemies active, the nearest eligible guard who sees an ordinary armed guard die retreats to seek aid. Requires range, facing and terrain sight. Paired kills, protected actors and recruits do not request aid. Off by default."
        } else if self == Self::Tenchu2 && item == Item::ReinforcementLimit {
            "With Keep all enemies active, stop optional aid at this total actor count, including the player and corpses. 0 means unlimited. With normal activation, optional Coward calls retain a 30-actor limit. Kill-all missions also retain their native quota limit. Existing actors are kept."
        } else if self == Self::Tenchu2 && item == Item::BloodPlayerDeath {
            "Add a pool beneath the player's finished, grounded corpse when the native death has no pool. Uses the death style, size and retention settings. Existing source pools still follow Death pool / star; this option does not duplicate them."
        } else if self == Self::Tenchu2 && item == Item::DistantDoors {
            "Draw doors, training signs and other scenery outside the source camera's range when fog is disabled or extended, or while using a custom camera. Current positions and destroyed objects are respected. Collision, triggers and activation stay unchanged. Off restores source drawing."
        } else if self == Self::Tenchu2 && item == Item::SightDistance {
            "GAMEPLAY EDIT: scale native notice, recognition, forgetting and corpse-detection distances, including guards approaching bait. Sight angles, terrain checks and activation remain original. 100% restores source ranges; resets on a new area."
        } else if self == Self::Tenchu2 && item == Item::Stealth {
            "Guards ignore the player and corpses and return to their original idle/patrol behavior. Already committed attacks and projectiles can still hurt; use God mode for protection. Scripted sequences and fights against other actors remain active. Resets on a new area unless Remember Experiment toggles is enabled."
        } else if self == Self::Tenchu2 && item == Item::KeepEnemiesActive {
            "GAMEPLAY EDIT: keep all placed native actors simulating, patrolling and animating regardless of distance or the original activation budget. Scripted holds and deaths remain intact. Changes RNG and encounters; can cost more CPU. Off restores source distance/budget activation at its next check."
        } else if self == Self::Tenchu2 && item == Item::GameplayPreset {
            "During a mission, apply Original, Living world, Keen guards, Relaxed stealth or Practice to activation, sight, cutscene speed and practice tools. Resets other optional gameplay tweaks and disables armour. Keeps graphics, character overrides, inventory and mission progress. Sight resets on a new area; practice tools carry over with Remember Experiment toggles. Activation and cutscene speed remain saved."
        } else if self == Self::Tenchu2 && item == Item::QuickShurikenDodge {
            "GAMEPLAY EDIT: alert armed enemies use their own sidestep as soon as the player aims a shuriken at them, at most once per second. Requires clear terrain sight and an available dodge; does not interrupt attacks, injuries, scripts or forced navigation. Off keeps T2's original chance to evade thrown projectiles."
        } else if self == Self::Tenchu2 && item == Item::StrictCorpseSight {
            "GAMEPLAY EDIT: corpse discoveries also require clear terrain sight from the guard's eye height to the animated corpse root. T2's original half-height-to-position ray, scan cadence, range, facing and shared alerts still apply. Off restores the original single ray."
        } else if self == Self::Tenchu2 && item == Item::MultiTargetAttacks {
            "GAMEPLAY EDIT: player melee swings can keep hitting new enemies throughout their active frames. Each striking limb can hit a given enemy once per swing. Damage, blocks, recoil, weapon clashes and swing timing stay native. Off restores T2's original hit consumption."
        } else if self == Self::Tenchu2 && item == Item::AttackAssist {
            "GAMEPLAY EDIT: prefer a nearby enemy in front with a clear terrain path and retain it through a combo. Turn only during the original wind-up; reach, damage and active frames stay native. Stealth, ranged, backward and airborne attacks keep their original controls. Off restores T2's original nearest-target selection and steering."
        } else if self == Self::Tenchu2 && item == Item::DetectionDamage {
            "GAMEPLAY EDIT: each guard's first direct sighting deals normal damage. After fully calming down, seeing the player again increases that guard's melee and projectile damage. Shared alarms and brief sight loss do not count. Turning this off, setting the maximum to zero, or starting a new area resets encounters."
        } else if self == Self::Tenchu2 && item == Item::SharpText {
            "Sharp health, Ki and item digits, equipment counts, results numbers and clearer disc-derived briefing calligraphy. Story dialogue and menu descriptions already use outline text. HUD icons and menu artwork use the independent Replacement artwork switch and T2 pack."
        } else if self == Self::Tenchu2 && item == Item::SaveState {
            "F11 saves native T2 gameplay or a 3D cutscene, including imported T1 stages. Overwrites the selected T2 slot, separate from Gaisen slots. Retains campaign/retry context, overrides and presentation effects."
        } else if self == Self::Tenchu2 && item == Item::LoadState {
            "F12 loads the selected T2 state and pauses until F3. Open native T2 first; imported T1 states require the same stage, source character, layout and language. Current graphics remain in use. Loading does not write campaign progress."
        } else if self == Self::Tenchu2 && item == Item::StateSlot {
            "Select one of five native T2 save slots. These are separate from Gaisen slots and require the same game version."
        } else if self == Self::Tenchu2 && matches!(item, Item::Rewind | Item::RewindHistory) {
            "Record up to 30 seconds of native T2 gameplay and 3D cutscenes, including imported T1 stages. Ctrl+F12 plays backward; the timeline seeks or plays forward, and F3 resumes from the selected state. Menus and movie playback are omitted. Export selected frames or import a T2 recording under General. History uses at most 96 MiB and may be shorter for large scenes."
        } else if self == Self::Tenchu2 && item == Item::ResetTweaks {
            "Restore normal simulation speed, original sight and activation, native stance buttons, and disable optional walking/sheathing, dismemberment, enemy/combat tweaks, God mode, never noticed, bleeding and click tools. Keeps graphics, character overrides, armour, inventory and the current mission state."
        } else if self == Self::Tenchu2 && item == Item::Reset {
            "Reset all saved preferences and debug tools, including character overrides and simulation tweaks. Keeps the current mission, armour and inventory; does not undo actor edits, kills or campaign progress."
        } else {
            fallback
        }
    }

    pub fn unavailable(self, item: Item) -> Option<&'static str> {
        use Item::*;
        use tenchu_core::effects::RumbleAction;
        if matches!(item, Taizen(_)) && self != Self::Taizen {
            return Some("Only available in Shinobi Taizen.");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if item == StartupGame {
            return None;
        }
        if self == Self::Taizen {
            return (!super::taizen::supported(item))
                .then_some("This setting is unavailable in Shinobi Taizen.");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self == Self::Kurenai {
            return match item {
                KurenaiCharacterShadows
                | KurenaiStageBlur
                | KurenaiCompactFlames
                | KurenaiSplit
                | KurenaiPartnerMarker
                | KurenaiMenuGuide
                | KurenaiEnglishMenus
                | KurenaiEnglishSubtitles
                | KurenaiRepeatJumps
                | KurenaiPlayerPools
                | KurenaiBody(0..=1)
                | RfdMoveset(0..=1)
                | KurenaiWeapon(0..=1)
                | KurenaiVoice(0..=1) => None,
                DistantDoors | HeroModels | CharacterRefinement | ModelDetail | SmoothModels
                | WeaponReflections => None,
                BloodRunoff | BloodModels | BloodWeapons | WeaponBloodMetalOnly
                | WeaponBloodCoverage | WeaponBloodFlow => None,
                SkyTint
                | DirectionalIntensity
                | DirectionalColor
                | DirectionalAzimuth
                | DirectionalElevation
                | DirectionalResolution
                | DirectionalRadius
                | IndoorLighting
                | TimeClock
                | TimeOfDay
                | TimeSpeed
                | SunStrength
                | MoonStrength
                | DayAmbient
                | NightAmbient
                | SunPath
                | DayRelighting => None,
                FoliageDetail | VegetationVariation | FallingLeaves | LeafDensity => None,
                GrappleDetail | ContactSparks | SparkDensity | Gunfire | ContactSplashes
                | ContactScatter => None,
                HairMotion | ClothMotion | EquipmentMotion | BodyMotion | MotionStrength
                | MotionResponse | MotionWind => None,
                Water | WaterReflective | WaterRipples | WaterReflections | WaterFlow
                | WaterFoam | WaterSpray | WaterDetail => None,
                BloodPreset | BloodHit | BloodGround | BloodDeath | BloodAmount | BloodDrips
                | BloodSeconds | BloodSpurts | DeathGush | GushStyle | GushSeconds
                | BloodDeathSize | BloodRetain | BloodConform | BloodyFootprints | CorpseSmears
                | BloodFadeSeconds | BloodWaterSeconds | BloodWaterFlow | BloodMarks
                | BloodMemory | ClearBlood => None,
                Weather | WeatherAmount | WeatherWind | WeatherHeading | WeatherQuality
                | WeatherDistance | Wetness | RainReflections | PuddleCoverage | PoolingSpeed
                | SnowCover | SnowDrift | Footprints | FootprintSeconds | ClearFootprints
                | RainHaze | RainStreaks | RoofRunoff | RunoffAmount | ClearWeather
                | StormLightning | StormBolts | StormInterval | StormThunder | ThunderStyle
                | RainVolume | WindVolume => None,
                WaitAfterDeath | LiveDeathScene | StealthCamera | Interpolation | Reset => None,
                Post | Filmic | Bloom | BloomThreshold | Occlusion | OcclusionRadius | Contrast
                | Saturation | Temperature | Gamma | Vignette | Sharpen | FogTint | Haze => None,
                Sheathing | DoubleGuard | UnarmedAttacks | GuardDraw | UnarmedGuard
                | SheathedSpeed | SheathedVisibility | SheathedDamage | SheathedOneHit
                | StaySheathed | StayUnarmed => None,
                CircleAction | GuardControls | BackSpecial | CameraRelative | AlignAim
                | StealthChoice | MusicWhilePaused => None,
                ReinforcementsPerCall
                | ReinforcementLimit
                | RandomReinforcements
                | WitnessedKillReinforcements => None,
                MenuButtons | Fps | Performance | Focus | MenuPause | Fullscreen | Vsync | Hud
                | Volume | Vibration | VibrationIntensity | KurenaiVibration(_) | Pause | Step
                | Speed | CutsceneSpeed | Screenshot | PhotoMode | FreeCamera | FlightSpeed
                | Fov | FocusPlayer | FocusActor | Actor | FollowActor | FollowDistance
                | Overhead | SaveCamera | RecenterOrbit | MouseSensitivity | StickSensitivity
                | StickDeadzone | InvertCameraX | InvertCameraY | RestoreCamera | Preset
                | Retro | StealthBlur | HideCinematicBars | Fog | FogDistance | Textures
                | Exposure | Shading | Hitboxes | Collision | CollisionOnly | Events | Labels
                | Patrols | Trail | SoundTriggers | Sight | SightStance | Xray | InspectActor
                | Shadows | Lighting | FireLights | LampLights | LightCount | LightAmbient
                | FlameMotion | HeatShimmer | ShadowCount | LightResolution | LightSourceSize
                | ShadowSoftness | LightRadius | LightIntensity | LightMarkers | FocusLight
                | DebugLight | PlaceLight | PlayerLight | FollowLight | LightAxis(0..=2)
                | ShadowPreview | StateSlot | SaveState | Target(0..=2) | PlayerPosition
                | CameraPosition | ActorPosition | SnapFloor | Teleport | SpawnActor
                | MoveActor | KillActor | RemoveActor | PickTeleport | PickActorPosition
                | ClickKill | ClickTeleport | LoadState | RewindHistory | RewindSpeed
                | Randomizer | Rewind | KurenaiPlayer | KurenaiWidescreen | KurenaiAllAreas
                | KurenaiHudSize | SharpText | KurenaiHealth | KurenaiSkills | GodMode
                | Stealth | Armor | GiveItems | ClearItems | Inventory(_) | RememberExperiment
                | RememberItems | ReduceItemCounts | SightDistance | KeepEnemiesActive
                | MultiTargetAttacks | QuickShurikenDodge | StrictCorpseSight | DetectionDamage
                | DetectionDamageLimit | AttackAssist | IndependentAttacks | Filtering
                | BehaviorProfiles | BehaviorCombat | BehaviorIdle | BehaviorProgression
                | BehaviorSeed | BehaviorQuickTurns | BehaviorShuriken | ActorCombat
                | ActorIdle | AnalogWalking | WalkThreshold | Bleeding | BleedingDetails
                | BleedChance | BleedSeconds | BleedDamage | BandageLoadout | Bandages
                | UseBandage | MedicineBleeding | Magnification | Antialiasing | ResetTweaks
                | GameplayPreset | AssetPack | ReloadAssets | RenderResolution | Upscale
                | SurfaceDetail | SurfaceStrength => None,
                _ => Some("This setting is unavailable in Kurenai."),
            };
        }
        if matches!(
            item,
            KurenaiPlayer
                | KurenaiBody(_)
                | KurenaiWeapon(_)
                | KurenaiVoice(_)
                | KurenaiHealth
                | KurenaiSkills
                | KurenaiWidescreen
                | KurenaiSplit
                | KurenaiPartnerMarker
                | KurenaiMenuGuide
                | KurenaiEnglishMenus
                | KurenaiEnglishSubtitles
                | KurenaiRepeatJumps
                | KurenaiCharacterShadows
                | KurenaiStageBlur
                | KurenaiCompactFlames
                | KurenaiPlayerPools
                | KurenaiHudSize
                | KurenaiAllAreas
        ) {
            return Some("Only available in Kurenai.");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(item, KurenaiVibration(_)) {
            return Some("Only available in Kurenai.");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(
            item,
            RfdVibration(_)
                | RfdBody(0..2)
                | RfdMoveset(0..2)
                | RfdWeapon(0..2)
                | RfdVoice(0..2)
                | RfdExtraVoices
        ) {
            return (self != Self::Darkness)
                .then_some("Available during Return from Darkness play.");
        }
        if self == Self::Darkness {
            return match item {
                Rewind | RewindHistory | RewindSpeed | StateSlot | SaveState | LoadState => None,
                SubtitleLanguage | HairMotion | ClothMotion | EquipmentMotion | BodyMotion
                | MotionStrength | MotionResponse | MotionWind | FoliageDetail
                | VegetationVariation | FallingLeaves | LeafDensity => None,
                SharpText | AssetPack | ReloadAssets | RenderResolution | Upscale | HeroModels
                | CharacterRefinement | SmoothModels | ModelDetail | GrappleDetail => None,
                Bleeding | BleedingDetails | BleedChance | BleedSeconds | BleedDamage
                | BandageLoadout | Bandages | UseBandage | MedicineBleeding => None,
                ReinforcementsPerCall
                | RandomReinforcements
                | WitnessedKillReinforcements
                | ReinforcementLimit => None,
                BehaviorProfiles | BehaviorCombat | BehaviorShuriken | BehaviorIdle
                | BehaviorQuickTurns | BehaviorProgression | BehaviorSeed | ActorCombat
                | ActorIdle => None,
                Sheathing | DoubleGuard | UnarmedAttacks | GuardDraw | UnarmedGuard
                | SheathedSpeed | SheathedVisibility | SheathedDamage | SheathedOneHit
                | StaySheathed => None,
                CircleAction | GuardControls | BackSpecial | CameraRelative | AlignAim
                | RfdFastLoading | RfdWidescreen | RfdAllAreas | RfdUnlockMultiplayer
                | RfdDeathChance | RfdStealthHead(0..6) | AnalogWalking | WalkThreshold
                | StrictCorpseSight | IndependentAttacks | QuickShurikenDodge | AttackAssist
                | MultiTargetAttacks | DetectionDamage | DetectionDamageLimit | Randomizer
                | ContactScatter | ContactSparks | SparkDensity | ContactSplashes | Gunfire => None,
                EnemyExecutions
                | ExecutionRange
                | ExecutionVariants
                | ExecutionPolearmDemon
                | ExecutionDecapitation
                | ExecutionAnimations => None,
                Dismemberment | SeverDive | SeverArms | SeverSide | PlayerDismemberment
                | PlayerSeverHead | PlayerSeverArms | PlayerSeverSide | HeadRest => None,
                SeveredStyle | SeveredBlood | SeveredSeconds | BloodPreset | BloodHit
                | BloodGround | BloodDeath | BloodDeathSize | BloodAmount | BloodPlayerDeath
                | BloodRetain | BloodConform | BloodFadeSeconds | BloodWaterSeconds
                | BloodWaterFlow | BloodMarks | BloodMemory | ClearBlood | BloodRunoff
                | BloodyFootprints | CorpseSmears | BloodWeapons | WeaponReflections
                | WeaponBloodMetalOnly | WeaponBloodCoverage | WeaponBloodFlow | DeathGush
                | GushStyle | GushSeconds | BloodModels | BloodDrips | BloodSeconds
                | BloodSpurts => None,
                Weather | WeatherAmount | WeatherWind | WeatherHeading | WeatherQuality
                | WeatherDistance | Wetness | RainReflections | PuddleCoverage | PoolingSpeed
                | RainHaze | RainStreaks | SnowCover | SnowDrift | Footprints
                | FootprintSeconds | ClearFootprints | RoofRunoff | RunoffAmount | ClearWeather
                | StormLightning | StormBolts | StormInterval | StormThunder | RainVolume
                | WindVolume | ThunderStyle | BakedSnowFootprints => None,
                Volume
                | MusicWhilePaused
                | WaitAfterDeath
                | LiveDeathScene
                | Vsync
                | Fullscreen
                | Fps
                | Performance
                | Focus
                | MenuPause
                | MenuButtons
                | Retro
                | Preset
                | Vibration
                | VibrationIntensity
                | Speed
                | CutsceneSpeed
                | PhotoMode
                | Pause
                | Step
                | Screenshot
                | Fog
                | FogDistance
                | DistantDoors
                | Exposure
                | Textures
                | Shading
                | Filtering
                | Magnification
                | SurfaceDetail
                | SurfaceStrength
                | Antialiasing
                | Hud
                | StealthCamera
                | StealthBlur
                | Interpolation
                | HideCinematicBars
                | RecoverEyes
                | FogTint
                | Haze
                | Post
                | Filmic
                | Bloom
                | BloomThreshold
                | Occlusion
                | OcclusionRadius
                | Contrast
                | Saturation
                | Temperature
                | Gamma
                | Vignette
                | Sharpen
                | GodMode
                | Stealth
                | Armor
                | SightDistance
                | KeepEnemiesActive
                | RememberExperiment
                | RememberItems
                | ReduceItemCounts
                | GiveItems
                | ClearItems
                | Inventory(_)
                | Actor
                | InspectActor
                | KillActor
                | ActorPosition
                | MoveActor
                | SpawnActor
                | RemoveActor
                | PickActorPosition
                | ClickKill
                | ClickTeleport
                | PickTeleport
                | Teleport
                | PlayerPosition
                | SnapFloor
                | Target(0..=2)
                | FreeCamera
                | FlightSpeed
                | Fov
                | FocusActor
                | FocusPlayer
                | FollowActor
                | Overhead
                | SaveCamera
                | RestoreCamera
                | FollowDistance
                | RecenterOrbit
                | MouseSensitivity
                | StickSensitivity
                | StickDeadzone
                | InvertCameraX
                | InvertCameraY
                | CameraPosition
                | Hitboxes
                | Collision
                | CollisionOnly
                | Xray
                | Labels
                | Sight
                | SightStance
                | Patrols
                | Events
                | SoundTriggers
                | Trail
                | GameplayPreset
                | Reset
                | ResetTweaks
                | Water
                | WaterReflective
                | WaterRipples
                | WaterReflections
                | WaterFlow
                | WaterFoam
                | WaterSpray
                | WaterDetail
                | Lighting
                | Shadows
                | FireLights
                | LampLights
                | LightCount
                | LightRadius
                | LightIntensity
                | LightAmbient
                | ShadowCount
                | ShadowPreview
                | LightResolution
                | ShadowSoftness
                | LightSourceSize
                | FlameMotion
                | HeatShimmer
                | BlobShadows
                | RfdStencilShadows
                | PlaceLight
                | PlayerLight
                | LightAxis(0..=2)
                | FollowLight
                | DebugLight
                | FocusLight
                | LightMarkers
                | SkyTint
                | IndoorLighting
                | TimeClock
                | TimeOfDay
                | TimeSpeed
                | SunStrength
                | MoonStrength
                | DayAmbient
                | NightAmbient
                | SunPath
                | DayRelighting
                | DirectionalIntensity
                | DirectionalColor
                | DirectionalAzimuth
                | DirectionalElevation
                | DirectionalResolution
                | DirectionalRadius => None,
                _ => Some("This tool is unavailable during Return from Darkness play."),
            };
        }
        if matches!(
            item,
            UsTitle | OpeningMovie | RnkCredits | RnkItems | RnkOptions
        ) && (self != Self::Gaisen || cfg!(target_arch = "wasm32"))
        {
            return Some(
                "Regional artwork and movies use connected T1 discs on desktop and Android.",
            );
        }
        if cfg!(target_arch = "wasm32") && matches!(item, RikimaruSheath | PreferT2Fists) {
            return Some("Importing Tenchu 2 discs is available on desktop and Android.");
        }
        if matches!(
            item,
            RfdFastLoading
                | RfdWidescreen
                | RfdAllAreas
                | RfdUnlockMultiplayer
                | RfdDeathChance
                | RfdStealthHead(_)
        ) {
            return Some("Available during Return from Darkness play.");
        }
        if self == Self::Gaisen && item == T2GameOver {
            return Some("Available in native Tenchu 2.");
        }
        if self == Self::Gaisen && item == SoundTriggers {
            return Some(
                "Sound-trigger inspection is available during native Tenchu 2 Japan play.",
            );
        }
        if self == Self::Gaisen
            && matches!(
                item,
                VibrationAction(
                    RumbleAction::Carry
                        | RumbleAction::Drowning
                        | RumbleAction::Scenery
                        | RumbleAction::Detection
                )
            )
        {
            return Some("This source vibration event is specific to native Tenchu 2.");
        }
        if matches!(
            item,
            Tenchu2Difficulty
                | Tenchu2Cinematics
                | Tenchu2Missions
                | Tenchu2Diagnostics
                | Tenchu2Launcher
                | NativeStealthHead(_)
                | NativeStealthTerrain
        ) {
            return (self != Self::Tenchu2).then_some(
                "Available during native Tenchu 2 Japan play. Use F6 to select an imported JP mission first.",
            );
        }
        if item == IndoorLighting {
            return Some("Indoor sky lighting is available in Return from Darkness.");
        }
        if item == RecoverEyes {
            return Some("Available during Return from Darkness play.");
        }
        if self == Self::Gaisen {
            return None;
        }
        match item {
            HudArt | StealthCamera | WallOverlap | RecoverEyes => {
                Some("This presentation option is available during T1 gameplay.")
            }
            ModelStealthKills | MixStealthKills => Some(
                "This imports T2 hero executions into the T1 runtime. Native T2 retains its campaign's paired kills.",
            ),
            PreferT2Fists => Some("Native Tenchu 2 already uses Tatsumaru's fist sounds."),
            RikimaruSheath => Some(
                "This replaces the built-in sheath on T1 Rikimaru during Gaisen play. Native T2 already uses its own sheath.",
            ),
            TrialTimer => Some(
                "This controls the timer in T1's Mission editor challenges and custom maps. Native T2 does not use that timer.",
            ),
            MissionHints => Some("The illustrated mission hint screens are specific to Gaisen."),
            ShopLighting => Some(
                "This relights the room in T1's equipment-screen artwork. Native T2 uses a different equipment screen without that room.",
            ),
            EnglishShuriken => Some(
                "This corrects T1's English Crimson Blade shop label. Native T2 JP uses its own Japanese item names, so the correction does not apply.",
            ),
            Lightning => Some(
                "This redraws Mei-Oh's T1 lightning attack. Native T2 does not emit that effect; weather lightning is controlled separately under Weather.",
            ),
            BurningSpatial | BurningVolume | BurningRange => Some(
                "These controls change T1's repeating burning-body crackle. Native T2's burn effect does not emit that loop; its original fire and injury sounds are unchanged.",
            ),
            IndependentAttacks => Some(
                "Native T2 already gives each fighter its own attack cooldown. This option removes T1's shared cooldown and is not needed here.",
            ),
            BehaviorQuickTurns => Some(
                "This changes T1's rapid turnaround command at a patrol loop boundary. Native T2 follows each authored waypoint turn at the actor's normal turn rate and has no corresponding command.",
            ),
            BehaviorShuriken => Some(
                "This optional finite shuriken loadout is for Gaisen Watchman guards. Native T2 retains its original item behavior.",
            ),
            StayUnarmed => Some("This changes automatic weapon drawing in the T1 controller."),
            StaySheathed => Some(
                "Native T2 already preserves the current weapon state after injury and knockdown. This option changes T1's automatic draw after recovery; it is not needed here.",
            ),
            DoubleGuard => None,
            GuardControls => Some(
                "Native T2 already has its original guard/dodge stance. Use Shift / Circle action to choose Circle or R1; this extra T1 R1 controller does not apply.",
            ),
            GuardDraw => Some(
                "This automatic draw option belongs to T1's extra R1 guard controller. Native T2 keeps its original weapon state when guarding; draw with an attack or enable Allow unarmed blocking.",
            ),
            VibrationAction(
                RumbleAction::WeaponClash
                | RumbleAction::JumpCollision
                | RumbleAction::Landing
                | RumbleAction::FlipLanding
                | RumbleAction::WaterEntry,
            ) => Some(
                "Native T2 does not emit a vibration request for this action. Its original motor events are controlled by the other rows.",
            ),
            Vibration | VibrationIntensity | VibrationAction(_) => None,
            Fullscreen if cfg!(target_os = "android") => {
                Some("Android manages the game window; fullscreen is a desktop setting.")
            }
            Fps | Performance | Focus | MenuPause | MusicWhilePaused | T2GameOver
            | WaitAfterDeath | LiveDeathScene | Volume | Fullscreen | Vsync | Hud | SharpText
            | SubtitleLanguage | HideCinematicBars | Preset | Retro | Fog | FogDistance
            | Textures | Shading | Exposure | Filtering | Interpolation | Magnification
            | SurfaceDetail | SurfaceStrength | Antialiasing | AssetPack | RenderResolution
            | Upscale | Post | Filmic | Bloom | BloomThreshold | Occlusion | OcclusionRadius
            | Contrast | Saturation | Temperature | Gamma | Vignette | Sharpen | FogTint | Haze
            | CutsceneSpeed | Pause | Step | Speed | FreeCamera | FlightSpeed | Fov
            | FocusPlayer | FocusActor | Actor | Overhead | SaveCamera | RestoreCamera
            | PhotoMode | Hitboxes | Labels | InspectActor | Xray | Trail | Sight | SightStance
            | Patrols | Events | SoundTriggers | Collision | CollisionOnly | Target(_)
            | PlayerPosition | CameraPosition | SnapFloor | Teleport | PickTeleport
            | ClickTeleport | KillActor | ClickKill | Screenshot | ActorPosition
            | PickActorPosition | MoveActor | RemoveActor | SpawnActor => None,
            MenuButtons | CircleAction | CameraRelative | AlignAim | FollowActor
            | FollowDistance | RecenterOrbit | MouseSensitivity | StickSensitivity
            | StickDeadzone | InvertCameraX | InvertCameraY | AnalogWalking | WalkThreshold
            | BackSpecial | NativeStealthTerrain | StealthChoice => None,
            CorpseDragging => Some(
                "This adds dragging to T1 gameplay. Native T2 already supports R1 + Circle corpse dragging with its authored carry animation.",
            ),
            Sheathing | UnarmedAttacks | UnarmedStyle | HeroUnarmedStyle(_) | UnarmedGuard
            | SheathedSpeed | SheathedVisibility | SheathedDamage | SheathedOneHit => None,
            Dismemberment | HeadRest | SaExecutionScene | SeverStealth | NativeStealthHead(_)
            | SeverDive | SeverArms | SeverSide | PlayerDismemberment | PlayerSeverHead
            | PlayerSeverArms | PlayerSeverSide | SeveredBlood | SeveredStyle | SeveredSeconds => {
                None
            }
            RememberExperiment | RememberItems | ReduceItemCounts | GodMode | Armor
            | SightDistance | Stealth | KeepEnemiesActive | GiveItems | ClearItems
            | Inventory(_) | Reset | ResetTweaks | GameplayPreset | QuickShurikenDodge
            | StrictCorpseSight | MultiTargetAttacks | FullEnemyMeleeDamage | AttackAssist
            | DetectionDamage | DetectionDamageLimit => None,
            BehaviorProfiles
            | BehaviorCombat
            | BehaviorIdle
            | BehaviorProgression
            | BehaviorSeed
            | ActorCombat
            | ActorIdle
            | ReinforcementsPerCall
            | RandomReinforcements
            | WitnessedKillReinforcements
            | ReinforcementLimit => None,
            Lighting | Shadows | FireLights | LightRadius | LightIntensity | LightAmbient
            | LightResolution | LightCount | ShadowCount | ShadowSoftness | LightSourceSize => None,
            LightMarkers | FocusLight | PlaceLight | PlayerLight | FollowLight | DebugLight
            | LightAxis(_) | ShadowPreview | FlameMotion | HeatShimmer => None,
            DirectionalIntensity
            | DirectionalColor
            | DirectionalAzimuth
            | DirectionalElevation
            | DirectionalRadius
            | DirectionalResolution
            | SkyTint
            | TimeClock
            | TimeOfDay
            | TimeSpeed
            | SunStrength
            | MoonStrength
            | DayAmbient
            | NightAmbient
            | SunPath
            | DayRelighting => None,
            LampLights | DistantDoors | BlobShadows => None,
            Weather | WeatherAmount | WeatherWind | WeatherHeading | WeatherQuality
            | WeatherDistance | Wetness | RainReflections | PuddleCoverage | PoolingSpeed
            | RainHaze | RainStreaks | SnowCover | SnowDrift | Footprints | FootprintSeconds
            | ClearFootprints | RoofRunoff | RunoffAmount | ClearWeather | StormLightning
            | StormBolts | StormInterval | StormThunder | RainVolume | WindVolume
            | ThunderStyle => None,
            ContactSparks | SparkDensity | ContactSplashes | GrappleDetail | BloodHit | Gunfire => {
                None
            }
            FoliageDetail | VegetationVariation | FallingLeaves | LeafDensity | ContactScatter
            | BakedSnowFootprints => None,
            GushStyle | DeathGush | GushSeconds => None,
            BloodPreset | BloodDrips | BloodSeconds | BloodSpurts | BloodWeapons
            | WeaponBloodMetalOnly | WeaponBloodCoverage | WeaponBloodFlow => None,
            BloodGround | BloodDeath | BloodPlayerDeath | BloodDeathSize | BloodRetain
            | BloodFadeSeconds | BloodWaterSeconds | BloodWaterFlow | BloodModels
            | BloodConform | BloodAmount | BloodMarks | BloodMemory | BloodRunoff
            | BloodyFootprints | CorpseSmears | ClearBlood => None,
            Water | WaterReflective | WaterRipples | WaterReflections | WaterFlow | WaterFoam
            | WaterSpray | WaterDetail => None,
            PlayerModel | ModelMoveset | MovesetModel | CombatStyle(_) | WeaponModel
            | VoiceModel | ModelPlayerMovement | ModelNoIdleTaunts => None,
            Bleeding | BleedingDetails | BleedChance | BleedSeconds | BleedDamage
            | BandageLoadout | Bandages | UseBandage | MedicineBleeding => None,
            ReloadModels | ReloadAssets | SmoothModels | ModelDetail | CharacterRefinement
            | HeroModels | WeaponReflections => None,
            BodyMotion | HairMotion | ClothMotion | EquipmentMotion | MotionStrength
            | MotionResponse | MotionWind => None,
            SaveState | LoadState | StateSlot => None,
            Rewind | RewindHistory | RewindSpeed => None,
            Randomizer => None,
            _ => Some(
                "Not implemented in native Tenchu 2 JP yet. Available in Gaisen; saved preferences are preserved.",
            ),
        }
    }

    pub fn unavailable_edit(self, edit: &Edit) -> Option<&'static str> {
        if self == Self::Kurenai
            && !matches!(
                edit,
                Edit::Preset(_)
                    | Edit::GameplayPreset(_)
                    | Edit::Coordinate(0..=2, _)
                    | Edit::Multiplayer
                    | Edit::EnemyReplacements(_)
                    | Edit::Randomizer
                    | Edit::Benchmark
                    | Edit::WeatherPreview(_)
                    | Edit::SeekRewind(_)
                    | Edit::ResumeRewind
                    | Edit::SelectRewind(_)
                    | Edit::PlayRewindForward
                    | Edit::RecordedVisuals(_)
                    | Edit::ExportRewind
                    | Edit::ImportRewind
                    | Edit::PresetLibrary
                    | Edit::Controls
                    | Edit::CombatSound(_)
                    | Edit::Campaign(_)
                    | Edit::Title(_)
                    | Edit::Diagnostics
                    | Edit::Preference(_)
                    | Edit::Reset(_)
                    | Edit::Change(_, _)
            )
        {
            return Some("This tool is unavailable in Kurenai.");
        }
        if self == Self::Darkness
            && matches!(
                edit,
                Edit::ImportUnarmed | Edit::ImportWang | Edit::ExportUnarmed
            )
        {
            return Some("This tool is unavailable during Return from Darkness play.");
        }
        match edit {
            Edit::Change(item, _) | Edit::Reset(item) => self.unavailable(*item),
            _ if self == Self::Gaisen => None,
            Edit::Preference(change) => change.capability().and_then(|item| self.unavailable(item)),
            Edit::Preset(_) | Edit::PresetLibrary | Edit::Controls | Edit::Campaign(_) => None,
            Edit::Multiplayer | Edit::Title(_) => None,
            Edit::EnemyReplacements(_) if self == Self::Kurenai => None,
            Edit::EnemyReplacements(_) => Some("Mission replacements support Gaisen and Kurenai."),
            Edit::Coordinate(axis, _) => self.unavailable(Item::Target(*axis)),
            Edit::Benchmark | Edit::WeatherPreview(_) => None,
            Edit::Diagnostics | Edit::CombatSound(_) => None,
            Edit::ImportUnarmed | Edit::ImportWang => Some(
                "This imports Tenchu 2 unarmed moves into T1. Native T2 already reads Tatsumaru and Wang Xiaohai from the running JP disc; select either under Unarmed style. Export is available here for use in T1 on other devices.",
            ),
            Edit::ExportUnarmed => None,
            Edit::GameplayPreset(_) => self.unavailable(Item::GameplayPreset),
            Edit::Randomizer => self.unavailable(Item::Randomizer),
            Edit::SeekRewind(_)
            | Edit::ResumeRewind
            | Edit::PlayRewindForward
            | Edit::SelectRewind(_)
            | Edit::ExportRewind
            | Edit::ImportRewind
            | Edit::RecordedVisuals(_) => self.unavailable(Item::Rewind),
        }
    }
}
