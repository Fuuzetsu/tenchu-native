use crate::checkpoint::PAGE;
use crate::{Movies, audio::Audio, files::Files, graphics::Graphics};
use std::{borrow::Cow, sync::Arc};
use tenchu_assets::{ReadAt, Result, disc::Disc};

#[allow(non_upper_case_globals)]
pub mod op {
    include!(concat!(env!("OUT_DIR"), "/services.rs"));
}

pub enum Memory<'a> {
    Preview {
        bytes: &'a mut [u8],
        writes: Vec<(usize, usize)>,
        original: Vec<u8>,
    },
    Tracked {
        bytes: &'a mut [u8],
        pages: &'a mut [Option<Arc<[u8]>>],
    },
    #[cfg(test)]
    #[expect(
        clippy::enum_variant_names,
        reason = "fixture constructor shares the production type name"
    )]
    Memory(&'a mut [u8]),
}

// Standalone fixtures use small borrowed arrays without a game or page cache.
#[cfg(test)]
pub(crate) use self::Memory::*;

impl Memory<'_> {
    fn data(&self) -> &[u8] {
        match self {
            Self::Tracked { bytes, .. } | Self::Preview { bytes, .. } => bytes,
            #[cfg(test)]
            Self::Memory(bytes) => bytes,
        }
    }

    fn writing(&mut self, start: usize, end: usize) -> &mut [u8] {
        match self {
            Self::Preview {
                bytes,
                writes,
                original,
            } => {
                if let Some(span) = bytes.get(start..end) {
                    writes.push((start, original.len()));
                    original.extend_from_slice(span);
                }
                bytes
            }
            Self::Tracked { bytes, pages } => {
                let first = start / PAGE;
                if first < pages.len() && start < end {
                    let last = end.div_ceil(PAGE).min(pages.len());
                    pages[first..last].fill(None);
                }
                bytes
            }
            #[cfg(test)]
            Self::Memory(bytes) => bytes,
        }
    }

    // Extra presentation passes can use the original mesh code, including its
    // scratch writes, without advancing the simulated device or dirtying checkpoints.
    pub(crate) fn preview<T>(
        &mut self,
        draw: impl FnOnce(&mut Memory<'_>) -> Result<T>,
    ) -> Result<T> {
        let mut preview = Memory::Preview {
            bytes: self.writing(0, 0),
            writes: Vec::new(),
            original: Vec::new(),
        };
        let result = draw(&mut preview);
        if let Memory::Preview {
            bytes,
            writes,
            mut original,
        } = preview
        {
            for (at, start) in writes.into_iter().rev() {
                bytes[at..at + original.len() - start].copy_from_slice(&original[start..]);
                original.truncate(start);
            }
        }
        result
    }

    pub(crate) fn copy(&mut self, to: u32, from: u32, len: u32) -> Result<()> {
        let end = from.checked_add(len).ok_or("Invalid RFD copy")? as usize;
        let limit = to.checked_add(len).ok_or("Invalid RFD copy")? as usize;
        if end > self.data().len() || limit > self.data().len() {
            return Err("Invalid RFD copy".into());
        }
        self.writing(to as usize, limit)
            .copy_within(from as usize..end, to as usize);
        Ok(())
    }

    pub fn bytes(&self, address: u32, len: usize) -> Result<Cow<'_, [u8]>> {
        let start = address as usize;
        let end = start
            .checked_add(len)
            .ok_or("Overflowing RFD memory span")?;
        if let Some(data) = self.data().get(start..end) {
            return Ok(Cow::Borrowed(data));
        }

        Err(format!("Invalid RFD read {start:#x}..{end:#x}"))
    }

    pub fn fill(
        &mut self,
        address: u32,
        len: usize,
        fill: impl FnOnce(&mut [u8]) -> Result<()>,
    ) -> Result<()> {
        let start = address as usize;
        let end = start
            .checked_add(len)
            .ok_or("Overflowing RFD memory span")?;
        if let Some(dest) = self.writing(start, end).get_mut(start..end) {
            return fill(dest);
        }

        Err(format!("Invalid RFD write {start:#x}..{end:#x}"))
    }

    pub fn edit<T>(
        &mut self,
        address: u32,
        len: u32,
        edit: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        let end = address.checked_add(len).ok_or("Invalid RFD buffer")? as usize;
        let start = address as usize;
        edit(
            self.writing(start, end)
                .get_mut(start..end)
                .ok_or("Invalid RFD buffer")?,
        )
    }

    pub fn write(&mut self, address: u32, bytes: &[u8]) -> Result<()> {
        self.fill(address, bytes.len(), |dst| {
            dst.copy_from_slice(bytes);
            Ok(())
        })
    }
    pub fn read<T: bytemuck::Pod>(&self, address: u32) -> Result<T> {
        Ok(bytemuck::pod_read_unaligned(
            &self.bytes(address, size_of::<T>())?,
        ))
    }

    pub fn string(&self, address: u32) -> Result<String> {
        let bytes = self.bytes(address, 512)?;
        let end = bytes
            .iter()
            .position(|&c| c == 0)
            .ok_or("Unterminated RFD name")?;
        String::from_utf8(bytes[..end].to_owned()).map_err(|e| e.to_string())
    }
}

macro_rules! simulation {
    (@capture $host:ident, $out:ident, collision) => { $host.collision.capture($out) };
    (@capture $host:ident, $out:ident, extra) => { crate::extra::capture(&$host.extra, $out) };
    (@capture $host:ident, $out:ident, extra_route) => { crate::extra::tenchu2::capture(&$host.extra_route, $out) };
    (@capture $host:ident, $out:ident, $field:ident) => { $out.value(&$host.$field) };
    ($($vis:vis $field:ident: $ty:ty,)*) => {
        pub struct Host<S> {
            pub files: Files<S>,
            pub(crate) props_frame:crate::model::live::Bindings,
            pub(crate) cues:crate::events::cues::Bindings,
            pub(crate) sky_data: crate::sky::Bindings,
            pub(crate) layout:crate::tools::snapshot::Layout,
            pub(crate) campaign: Option<crate::campaign::process::Bindings>,
            pub playback: crate::movie::Controller,
            pub(crate) shop: Option<Box<crate::items::room::Scene>>,
            pub(crate) heroes: Option<Box<crate::menu::heroes::Menu>>,
            pub(crate) multiplayer: Option<Box<crate::menu::multiplayer::Menu>>,
            pub(crate) options: Option<Box<crate::menu::options::Menu>>,
            pub(crate) tutorial: Option<Box<crate::menu::tutorial::Tutorial>>,
            pub(crate) paper: Option<crate::menu::paper::Background>,
            pub(crate) results: Option<Box<crate::results::Screen>>,
            pub(crate) mission_map: Option<Box<crate::menu::mission::Map>>,
            pub(crate) preview: Option<Box<crate::menu::mission::Preview>>,
            pub(crate) loading_screen: Option<Box<crate::menu::loading::Loading>>,
            pub exit: bool,
            $($vis $field: $ty,)*
        }

        #[derive(serde::Deserialize)]
        pub(crate) struct Simulation {
            $(pub(super) $field: $ty,)*
        }

        impl<S> Host<S> {
            pub(crate) fn capture<C: tenchu_assets::checkpoint::Capture>(&self, out: &mut C) -> std::result::Result<(),C::Error>{
                $(simulation!(@capture self, out, $field)?;)*
                Ok(())
            }
            pub(crate) fn resume(&mut self,state:Simulation){
                $(self.$field=state.$field;)*
            }
        }
    };
}

simulation! {
    pub input: crate::input::Input,
    areas: crate::areas::Areas,
    pub(crate) pool: crate::pool::Pool,
    pub(crate) tasks: crate::tasks::Tasks,
    pub(crate) events: crate::events::Director,
    pub collision: crate::collision::Stage,
    pub(crate) actors: crate::actors::Actors,
    animals: crate::animals::Animals,
    pub(crate) sky: crate::sky::Sky,
    pub(crate) rain: crate::rain::Storms,
    pub(crate) weather: crate::weather::Weather,
    pub(crate) charms: crate::effects::ofuda::Charms,
    pub(crate) burning: crate::effects::burning::Manager,
    pub(crate) cut_sprites: crate::effects::cut::Sprites,
    pub(crate) transitions: crate::effects::transitions::Transitions,
    pub(crate) smoke: crate::effects::smoke::Smoke,
    pub(crate) dust: crate::effects::dust::Dust,
    pub(crate) blood: crate::blood::Blood,
    pub(crate) impacts: Vec<glam::Vec3>,
    pub(crate) stop_gun_trails: bool,
    pub(crate) gunfire: Vec<crate::Gunfire>,
    pub(crate) water_contacts: Vec<crate::WaterContact>,
    pub(crate) lightning: crate::lightning::Lightning,
    pub fallen: crate::enemy::Roster<64>,
    pub noticeable: crate::enemy::Roster<30>,
    pub bodies: crate::bodies::Contacts,
    pub(crate) cut_enchantment:u32,
    pub(crate) spark_tail:[f32;4],
    pub(crate) portal_delay:i16,
    pub(crate) cut_sphere:u32,
    pub(crate) waterfall:u32,
    pub(crate) last_life:u32,
    pub(crate) timing: crate::campaign::process::tempo::Timing,
    pub terrain: crate::terrain::Terrain,
    pub(crate) extra: Option<crate::extra::Active>,
    pub(crate) extra_route: Option<crate::extra::tenchu2::Route>,
    pub(crate) rivers: crate::river::Rivers,
    skills: crate::effects::skill::Skills,
    pub(crate) wrath: crate::effects::wrath::Wrath,
    hud: crate::actors::hud::Overlay,
    joint_effects: crate::effects::joint::Overlays,
    pub(crate) cascades: crate::cascade::Cascades,
    pub(crate) trails: crate::cascade::Trails,
    pub flames: crate::flames::Flames,
    pub(crate) air: crate::wind::Air,
    pub lamps: crate::lighting::area::Selection,
    pub lights: crate::lighting::bank::Bank,
    pub views: crate::lighting::visibility::Views,
    pub(crate) maps:crate::map::Local,
    pub(crate) credits: Option<crate::results::credits::Roll>,
    pub death: crate::failure::Death,
    pub(crate) active_objective: [u32; 2],
    coop_rounds: [u8; 2],
    pub rng: crate::random::Random,
    pub save: crate::save::Slot,
    pub graphics: Graphics,
    pub(crate) props: crate::model::legacy::Cache,
    pub(crate) loading: crate::model::requests::Loading,
    pub(crate) models: crate::model::cache::Cache,
    pub(crate) scenery: crate::model::stage::load::Loader,
    pub(crate) submission: crate::model::submit::Submission,
    pub audio: Audio,
    pub ambience: crate::audio::ambient::Ambience,
    pub motors: [[u16; 2]; 4],
    pub(crate) movie_keys: u16,
    pub tools: crate::tools::Tools,
    pub(crate) outfits: [crate::model::outfit::Outfit; crate::arena::SLOTS],
    pub(crate) patrol_outfits: std::collections::BTreeMap<String, crate::model::outfit::Outfit>,
    pub(crate) camera_banks: crate::camera::Banks,
    pub(crate) navigation: crate::camera::Navigation,
}

impl<S: ReadAt> Host<S> {
    pub fn new(disc: Disc<S>, save: Option<Vec<u8>>, movies: Box<dyn Movies>) -> Result<Box<Self>> {
        Ok(Box::new(Self {
            props_frame: bytemuck::Zeroable::zeroed(),
            cues: bytemuck::Zeroable::zeroed(),
            sky_data: Default::default(),
            layout: Default::default(),
            campaign: None,
            input: Default::default(),
            areas: Default::default(),
            pool: Default::default(),
            tasks: Default::default(),
            events: Default::default(),
            shop: None,
            heroes: None,
            multiplayer: None,
            options: None,
            tutorial: None,
            paper: None,
            results: None,
            mission_map: None,
            preview: None,
            loading_screen: None,
            outfits: Default::default(),
            patrol_outfits: Default::default(),
            camera_banks: Default::default(),
            navigation: Default::default(),
            files: Files::open(disc)?,
            collision: Default::default(),
            actors: Default::default(),
            animals: Default::default(),
            sky: Default::default(),
            rain: Default::default(),
            weather: Default::default(),
            charms: Default::default(),
            burning: Default::default(),
            cut_sprites: Default::default(),
            transitions: Default::default(),
            smoke: Default::default(),
            dust: Default::default(),
            blood: Default::default(),
            impacts: Vec::new(),
            stop_gun_trails: false,
            gunfire: Vec::new(),
            water_contacts: Vec::new(),
            lightning: Default::default(),
            fallen: Default::default(),
            noticeable: Default::default(),
            bodies: Default::default(),
            cut_enchantment: 0,
            spark_tail: [0.; 4],
            portal_delay: 0,
            cut_sphere: 0,
            waterfall: 0,
            last_life: 0,
            timing: Default::default(),
            terrain: Default::default(),
            extra: None,
            extra_route: None,
            rivers: Default::default(),
            skills: Default::default(),
            wrath: Default::default(),
            hud: Default::default(),
            joint_effects: Default::default(),
            cascades: Default::default(),
            trails: Default::default(),
            flames: Default::default(),
            air: Default::default(),
            lamps: Default::default(),
            lights: Default::default(),
            views: Default::default(),
            maps: Default::default(),
            credits: None,
            death: Default::default(),
            active_objective: [0; 2],
            coop_rounds: [0; 2],
            rng: crate::random::Random(1),
            save: crate::save::Slot::new(save),
            graphics: Graphics::default(),
            props: Default::default(),
            loading: Default::default(),
            models: Default::default(),
            scenery: Default::default(),
            submission: Default::default(),
            audio: Audio::default(),
            ambience: Default::default(),
            playback: crate::movie::Controller::new(movies),
            motors: Default::default(),
            movie_keys: 0,
            tools: Default::default(),
            exit: false,
        }))
    }

    pub(crate) fn prepare_tasks(
        &mut self,
        ram: &mut Memory<'_>,
        paused: bool,
        freeze: u32,
        repeat: u32,
    ) -> Result<()> {
        for outfit in &mut self.outfits {
            outfit.prepare(ram, &mut self.graphics)?;
        }
        if let Some(challenge) = &self.tools.challenge {
            for slot in 0..128 {
                if let Some(id) = challenge.body(slot)
                    && let Some(outfit) = self.patrol_outfits.get_mut(id)
                {
                    outfit.prepare(ram, &mut self.graphics)?;
                }
            }
        }
        self.trails.begin(self.animals.beetle());
        self.tasks.start_frame(ram, paused, freeze, repeat)
    }

    pub fn request(&mut self, ram: &mut Memory<'_>, op: u32, args: [u32; 4]) -> Result<u32> {
        let [a, b, c, d] = args;
        if matches!(op, op::ClearMaps | op::LoadCollision | op::ReleaseCollision) {
            self.collision.revision = self.collision.revision.wrapping_add(1);
        }
        match op {
            op::InitTasks..=op::GameplaySuspended => {
                if op == op::InitTasks {
                    self.skills = Default::default();
                    self.smoke = Default::default();
                    self.transitions = Default::default();
                    self.cut_sprites = Default::default();
                    self.hud = Default::default();
                    self.joint_effects = Default::default();
                }
                return self.tasks.request(ram, &mut self.pool, op, args);
            }
            op::InitPool..=op::PoolResize => return self.pool.request(ram, op, args),
            op::RaisedAreas..=op::AlternateLight => {
                return self
                    .views
                    .request(&self.files.patches, &self.terrain, ram, op, args);
            }
            op::WeaponProfiles..=op::RedrawHeld => {
                return crate::model::weapons::request(self, ram, op, args);
            }
            op::WindStage => return self.stage_wind(ram, a, b, c),
            op::CreateGust => self.air.emit(
                glam::Vec3::from_array(ram.read(a)?),
                f32::from_bits(b),
                f32::from_bits(c),
                f32::from_bits(d),
            ),
            op::StartNeedle => {
                return crate::model::submit::needle::create(
                    ram,
                    &mut self.tasks,
                    &mut self.pool,
                    args,
                );
            }
            op::StepNeedle => {
                return self
                    .submission
                    .needle(ram, &self.files.priorities, &self.files.rig, args);
            }
            op::InitModelList..=op::DrawModel => {
                return self
                    .submission
                    .request(ram, &self.files.priorities, op, args);
            }
            op::JointBounds => crate::model::bounds(ram, a)?,
            op::BoundsOutsideView => return crate::model::visibility::test(ram, args),
            op::RotateJoint => {
                crate::model::motion::rotate(ram, a, self.files.rig.bone(b), ram.read(c)?, d)?
            }
            op::SceneIndex..=op::SwapScenePair => {
                return crate::model::requests::request(self, ram, op, args);
            }
            op::DropModel => self.drop_character(ram, a, b)?,
            op::FitPose => self.files.rig.fit(ram, args)?,
            op::SampleMotion => crate::model::motion::sample(ram, args)?,
            op::Rotation => {
                use crate::model::rotation;
                if c == 0 {
                    ram.write(a, bytemuck::bytes_of(&rotation::matrix(ram.read(b)?)))?;
                } else {
                    ram.write(a, bytemuck::bytes_of(&rotation::from_matrix(ram.read(b)?)))?;
                }
            }
            op::ResetJoints => crate::model::motion::step::reset(ram, a)?,
            op::JointPosition => {
                if b != 0 {
                    let point = crate::model::joint_point(ram, b, c)?;
                    ram.write(a, bytemuck::bytes_of(&point))?;
                }
            }
            op::AttachmentMatrix => {
                let matrix = crate::model::motion::step::socket(
                    ram,
                    b,
                    c,
                    ram.read(d)?,
                    self.files.rig.tables.axes,
                )?;
                ram.write(a, bytemuck::bytes_of(&matrix))?;
            }
            op::StageCloth => {
                crate::model::cloth::stage::frame(self, ram, a, b, ram.read(c)?, d != 0)?
            }
            op::OpenLegacy..=op::LegacyIndex => {
                return crate::model::legacy::request(self, ram, op, args);
            }
            op::DrawLegacyItem => {
                return crate::model::legacy::draw(self, ram, args);
            }
            op::DrawActorMesh => {
                return crate::model::pass::request(self, ram, args);
            }
            op::PrepareCamouflage | op::DrawCamouflage => {
                return crate::model::cloth::draw::request(&mut self.graphics, ram, op, args);
            }
            op::ClothReset..=op::ClothEnable => {
                return crate::model::cloth::request(ram, &mut self.rng, op, args);
            }
            op::CreateAttachment..=op::RetireAttachment => {
                return crate::model::attachment::request(
                    ram,
                    &mut self.tasks,
                    &mut self.pool,
                    op,
                    args,
                );
            }
            op::BeginAppearance..=op::DropAppearance => {
                return crate::model::appearance::actor(self, ram, op, args);
            }
            op::InitProp => {
                return crate::model::appearance::request(ram, &mut self.pool, op, args);
            }
            op::InitStageDraw => crate::model::draw_list::stage(ram, a, b)?,
            op::ModelViewport..=op::FinishModelFrame => {
                return crate::model::frame::request(self, ram, op, args);
            }
            op::PlayChannel | op::BlendChannel => {
                return crate::model::channels::request(ram, op, args);
            }
            op::ModelSlots
            | op::AnimationBank
            | op::ModelMesh
            | op::ModelReady
            | op::SwapModels => return crate::model::slots::request(ram, op, args),
            op::PlayActor
            | op::PlayShared
            | op::ActorPlayback
            | op::Pose
            | op::AdvanceModel
            | op::InitMotion
            | op::ExternalMotion
            | op::OffsetMotion
            | op::BaseMotion
            | op::BlendMotion
            | op::BlendExternal => {
                return crate::model::motion::step::request(
                    ram,
                    &mut self.collision,
                    &self.terrain,
                    &self.files.rig,
                    op,
                    args,
                );
            }
            op::ModelFloor => {
                let p = glam::Vec3::from_array(ram.read(a)?);
                let (y, index) = self
                    .collision
                    .model_floor(&self.terrain, p, f32::from_bits(b));
                if let Some(index) = index {
                    ram.write(c, bytemuck::bytes_of(&index))?;
                }
                return Ok(y.to_bits());
            }
            op::ModelSounds
            | op::CutSound
            | op::SelectSound
            | op::ChooseSound
            | op::FrameImpact
            | op::HitImpact
            | op::ImpactAttacker
            | op::BreakApart => {
                let reply = self
                    .blood
                    .impact(ram, &self.files.impacts, &mut self.rng, op, args)?;
                if op == op::HitImpact {
                    crate::model::detached::combat(
                        ram,
                        &mut self.rng,
                        self.tools.tweaks.dismemberment,
                        args,
                    )?;
                }
                return Ok(reply);
            }
            op::StartBurst => {
                return self
                    .blood
                    .start_boss(ram, &mut self.pool, &mut self.tasks, a);
            }
            op::BloodMode => return Ok(crate::blood::Blood::mode(a)),
            op::StartBleed => {
                return self
                    .blood
                    .start_bleed(ram, &mut self.pool, &mut self.tasks, a);
            }
            op::StartCut => {
                return self
                    .blood
                    .start_cut(ram, &mut self.pool, &mut self.tasks, a, b != 0);
            }
            op::StartBlood => {
                let point = if a == 0 {
                    None
                } else {
                    Some(glam::Vec3::from_array(ram.read(a)?))
                };
                return self
                    .blood
                    .start(ram, &mut self.pool, &mut self.tasks, point, b);
            }
            op::AddBlood => self.blood.add(
                ram.read(a)?,
                glam::Vec3::from_array(ram.read(b)?),
                f32::from_bits(c),
                d == 2,
            ),
            op::StartPoison => {
                return self.blood.start_poison(
                    ram,
                    &mut self.pool,
                    &mut self.tasks,
                    &mut self.rng,
                    a,
                    b != 0,
                );
            }
            op::AttachmentBlood => {
                let frame: crate::effects::Frame = ram.read(a)?;
                let start = frame.cursors(ram)?;
                crate::blood::blade::run(ram, frame, args, &mut self.rng)?;
                frame.tag(
                    ram,
                    &mut self.graphics.effects,
                    start,
                    crate::EffectLayer::BloodSpray,
                )?;
            }
            op::StartLightning => {
                return self.lightning.start(
                    ram,
                    &mut self.pool,
                    &mut self.tasks,
                    &mut self.rng,
                    a,
                    None,
                );
            }
            op::Flashing => return Ok(u32::from(self.lightning.flashing())),

            op::LoadSceneActor => return crate::actors::scene::load(ram, args),
            op::SceneAnimation => crate::actors::scene::perform(ram, &self.files.rig, args)?,
            op::RemoveSceneActor => crate::actors::scene::remove(ram, a, b)?,
            op::ReleaseSceneActor => return crate::actors::scene::release(ram, args),
            op::SkillDemo => {
                return crate::effects::skill::sequence::Playback {
                    skills: &mut self.skills,
                    actors: &mut self.actors,
                    audio: &mut self.audio,
                    tasks: &mut self.tasks,
                    pool: &mut self.pool,
                }
                .step(ram, args);
            }
            op::SkillDisplay => {
                crate::effects::skill::sequence::update_display(ram, &mut self.audio, args)?
            }
            op::SkillEffect => {
                self.skills
                    .run(ram, &mut self.rng, &mut self.graphics.queue, args)?
            }
            op::ScreenQuad => {
                let frame: crate::effects::Frame = ram.read(a)?;
                let mut view = frame.view(ram, 0)?;
                view.screen_quad(b as i32, c, d != 0);
                frame.append(ram, &view)?;
            }
            op::SnowRegion => {
                return Ok(crate::weather::snow_region(
                    &self.files.snow,
                    glam::Vec3::from_array(ram.read(a)?),
                ));
            }
            op::StartWeather => {
                return self.weather.start(
                    ram,
                    &mut self.pool,
                    &mut self.tasks,
                    &mut self.rng,
                    args,
                );
            }

            op::WeatherRegion => {
                return Ok(crate::rain::region(
                    a as i32,
                    b as i32,
                    glam::Vec3::from_array(ram.read(c)?),
                ) as u32);
            }
            op::StartRain => return self.rain.start(ram, &mut self.pool, &mut self.tasks, args),
            op::EndRain => self.rain.stop(),

            op::BindSky => self.sky_data = ram.read(a)?,
            op::BindModels => self.props_frame = ram.read(a)?,
            op::BindCues => {
                self.cues = ram.read(a)?;
                self.cues.frame.clear(ram)?;
            }
            op::StartDrips => crate::effects::splash::cave::drips(self, ram, a)?,
            op::StartExplosion => crate::effects::explosion::start(self, ram, a, b != 0)?,
            op::StartStrikeSparks => {
                return crate::effects::fireworks::strike(
                    self,
                    ram,
                    a,
                    ram.read(b)?,
                    ram.read(c)?,
                    ram.read(d)?,
                );
            }
            op::LaunchRocket => return crate::items::rocket::step(self, ram, args),
            op::StartKaryu..=op::StartTimedAura => {
                return crate::effects::rites::start(self, ram, op, args);
            }
            op::StartWire => {
                return crate::effects::strike::wire(self, ram, ram.read(a)?, ram.read(b)?, c);
            }
            op::StartBlow => {
                return crate::effects::strike::blow::start(self, ram, ram.read(a)?, ram.read(b)?);
            }
            op::StartTuba => return crate::effects::strike::sparks(self, ram, a),
            op::StartIce..=op::StepIce => {
                return crate::effects::strike::ice::request(self, ram, op, args);
            }
            op::StartCharge | op::ReleaseCharge => {
                return crate::effects::charge::action(self, ram, a, op == op::ReleaseCharge);
            }
            op::StartGatotu | op::ReleaseGatotu | op::CancelGatotu => {
                return crate::effects::gatotu::action(self, ram, op, a, b);
            }
            op::StartMuramasa => return crate::effects::blade::start(self, ram, a),
            op::StartVanish | op::StartDeathAura => {
                return crate::effects::vanish::start(self, ram, a, b);
            }
            op::DarkSpout => {
                return crate::effects::blast::columns::spout(
                    self,
                    ram,
                    [a, 85f32.to_bits(), 0x181e23, 0],
                );
            }
            op::StartKimTo => return crate::effects::storm::start(self, ram, a),
            op::StartOni | op::StartOniAura | op::SetOniAura => {
                return crate::effects::oni::start(self, ram, op, args);
            }
            op::StartStageNine => return crate::effects::cocoon::start(self, ram),
            op::StartPoem => return crate::effects::poem::start(self, ram),
            op::StartWind => {
                return crate::effects::story::wind(
                    self,
                    ram,
                    crate::wind::Parameters {
                        horizontal: f32::from_bits(a),
                        vertical: f32::from_bits(b),
                        period: c as i16,
                    },
                );
            }
            op::StartSky..=op::Footprints => {
                return self.sky.request(
                    ram,
                    &mut self.pool,
                    &mut self.tasks,
                    &self.files.skies,
                    op,
                    args,
                );
            }
            op::StartAnimals => {
                if a == u32::from(crate::extra::STAGE) {
                    let map = &self
                        .extra
                        .as_ref()
                        .ok_or("Missing extra-stage animals")?
                        .map;
                    let spawns = map
                        .animals
                        .iter()
                        .map(|a| a.spawn(&self.files.animals))
                        .collect::<Result<Vec<_>>>()?;
                    self.animals
                        .start_custom(ram, &mut self.tasks, &mut self.pool, &spawns, c)?;
                    return Ok(0);
                }
                return self.animals.start(
                    ram,
                    &mut self.tasks,
                    &mut self.pool,
                    &self.files.animals,
                    args,
                );
            }
            op::AnimalModel => return self.animals.model(a),
            op::ReleaseAnimal => {
                self.animals.release(a);
                return Ok(0);
            }
            op::AnimalFrame => {
                let party = if b == 1 && self.story_room() {
                    Some(self.story_players(ram, ram.read(self.layout.players)?)?)
                } else {
                    None
                };
                return self.animals.frame(
                    ram,
                    party,
                    &mut self.collision,
                    &self.terrain,
                    &mut self.rng,
                    args,
                );
            }
            op::PlaceActor => {
                let position = ram.read(b)?;
                crate::actors::position::place(ram, a, position)?;
            }
            op::PositionPair => {
                let point = self
                    .files
                    .regions
                    .pairs
                    .get(b as usize)
                    .and_then(|pair| pair.get(c as usize))
                    .ok_or("Invalid RFD paired start")?;
                crate::actors::position::pair(ram, a, *point)?;
            }
            op::CheckResponse => return self.check_response(ram, a, b),
            op::CheckBladeClash => return self.check_clash(ram, args),
            op::WatchClash => crate::actors::player::clash::watch(ram, a, b != 0)?,
            op::StageDefeat => return self.trap_defeat(ram, args),
            op::DefeatShot => return crate::actors::pit::defeat_shot(ram, args),
            op::CheckActorEffect => return crate::actors::player::hit::timed::check(ram, args),
            op::FallingActor => return crate::actors::pit::update(ram, args),
            op::StartInfo..=op::HudFrame => crate::actors::health::stage::request(
                ram,
                &mut self.pool,
                &mut self.tasks,
                &mut self.graphics.queue,
                op,
                args,
            )?,
            op::AlertSymbol => {
                return crate::actors::health::stage::alert::display(
                    ram,
                    &mut self.pool,
                    &mut self.tasks,
                    &mut self.graphics.queue,
                    args,
                );
            }
            op::AlertSparks => crate::actors::health::stage::alert::sparks(
                ram,
                &mut self.rng,
                &mut self.graphics.queue,
                args,
            )?,
            op::BeginItemDisplay => {
                return crate::items::controls::begin(ram, self.tasks.gameplay_suspended(), args);
            }
            op::ControlItems => {
                return crate::items::controls::control(ram, &mut self.tools.wounds, args);
            }
            op::ItemCursor => {
                return crate::items::controls::cursor(ram, &mut self.graphics.queue, args);
            }
            op::TextReset..=op::WideLines => {
                return self.graphics.text.request(
                    &mut self.graphics.queue,
                    &self.files.hud.font,
                    ram,
                    op,
                    args,
                );
            }
            op::HudHealth..=op::RecordedPickup => {
                let mut hud = crate::graphics::hud::Hud {
                    queue: &mut self.graphics.queue,
                    atlas: &self.files.hud,
                };
                match op {
                    op::HudHealth..=op::HudNumber => hud.health(ram, op, args)?,
                    op::PlayerGauge | op::DamageTrail => hud.player_gauge(ram, op, args)?,
                    op::PickupNotice | op::RecordedPickup => {
                        hud.pickup(ram, &mut self.graphics.text, args, op == op::RecordedPickup)?
                    }
                    _ => hud.icons(ram, op, args)?,
                }
            }
            op::QueueHealth..=op::ShareHealth => crate::actors::health::request(ram, op, args)?,
            op::FallZone => {
                return Ok(self
                    .terrain
                    .in_fall_zone(&self.files.regions, a, ram.read(b)?, c as i32)
                    .into());
            }
            op::TrapResponse => return self.trap_response(ram, args),
            op::ResetRoomDraws => return crate::areas::rooms::reset_draws(ram, a, b),
            op::ResetStage..=op::UpdateActorLights => {
                return crate::terrain::lifecycle::request(self, ram, op, args);
            }
            op::StartStageScene => return crate::areas::startup::request(self, ram, args),
            op::StepRoom => return crate::areas::rooms::request(self, ram, args),
            op::Hives => return crate::scenery::hive::request(self, ram, args),
            op::MissionTimer => return crate::campaign::process::tempo::update(ram, args),
            op::StageHazards => return crate::scenery::hazards::request(self, ram, args),
            op::Hands => return crate::scenery::hands::request(self, ram, args),
            op::StageSeals => return crate::scenery::seals::request(self, ram, args),
            op::StageTraps => return crate::scenery::traps::request(self, ram, args),
            op::Breakable => return crate::scenery::breakage::request(self, ram, args),
            op::SceneTarget => return crate::doors::targets::request(self, ram, args),
            op::PlaceScenery | op::StepScenery | op::DropScenery => {
                return crate::scenery::request(self, ram, op, args);
            }
            op::DoorManager..=op::DoorLock => return crate::doors::request(self, ram, op, args),
            op::CreateTrapdoor => {
                return crate::trapdoors::create(
                    ram,
                    &mut self.pool,
                    &mut self.tasks,
                    &self.files.regions,
                    args,
                );
            }
            op::Trapdoor => return self.trapdoor(ram, args),
            op::RevolvingZone..=op::ReleaseRevolving => {
                return crate::revolving::request(
                    ram,
                    &self.files.regions,
                    &mut self.pool,
                    &mut self.tasks,
                    op,
                    args,
                );
            }
            op::Flare => return crate::effects::Frame::flare(ram, &self.files.flares, args),
            op::BladeRibbon => return crate::effects::ribbon::draw(ram, args),
            op::RippleEmitter => return crate::effects::ripple::source(self, ram, a),
            op::StageRipple => {
                return crate::effects::ripple::at(self, ram, ram.read(a)?, b, c != 0);
            }
            op::StartWrath | op::StepWrath => {
                return crate::effects::wrath::request(self, ram, op, args);
            }
            op::FlyingOfuda..=op::StepOfudaSphere => {
                return crate::effects::ofuda::flight::request(self, ram, op, args);
            }
            op::FallingOfuda | op::StepOfuda => {
                return crate::effects::ofuda::request(self, ram, op, args);
            }
            op::BurningManager..=op::StepJointFire => {
                return crate::effects::burning::request(self, ram, op, args);
            }
            op::ContinuePrompt..=op::StepDefeatText => {
                return crate::failure::prompts::request(self, ram, op, args);
            }
            op::StartBanner | op::MatchBanner => {
                return crate::results::banner::request(self, ram, op, args);
            }
            op::StartLesson..=op::StepLesson => {
                return crate::results::lesson::request(self, ram, op, args);
            }
            op::StartObjective..=op::SoloClear => {
                return crate::results::clear::request(self, ram, op, args);
            }
            op::VersusClear => return self.versus(ram, a, b),
            op::ObjectiveDisplay => return self.objective_display(ram, a, b, c),
            op::CoopObjective => {
                return crate::results::coop::objective(
                    ram,
                    [a, self.active_objective[0], c, d],
                    ram.read::<u32>(self.layout.flags)? & 0x4000000 == 0,
                    &mut self.coop_rounds,
                    self.tools.waves.as_ref(),
                    &self.files.objectives,
                );
            }
            op::EscortRoute => {
                return crate::results::coop::escort(
                    ram,
                    &self.files.rig,
                    &self.files.objectives.escort,
                    args,
                );
            }
            op::InitTitle..=op::DrawLogo => return crate::menu::title::step(self, ram, op, args),
            op::StartLoading => return crate::menu::loading::start(self, ram, args),
            op::UpdateLoading => return crate::menu::loading::update(self, ram, args),
            op::StartTitle => return crate::menu::title::start(self, ram, a, b),
            op::AdvanceTimers..=op::PostMissionWait => {
                return crate::campaign::process::step(self, ram, op, args);
            }
            op::OpenDefeat | op::DefeatScene => {
                return crate::failure::scenes::request(self, ram, op, args);
            }
            op::GameOver => return crate::failure::step(self, ram, args),
            op::ChangeCloud => return crate::effects::transitions::cloud(self, ram, ram.read(a)?),
            op::TimedFlash => crate::effects::transitions::timed(self, ram, a as i16, b as i16)?,
            op::StartSmokeBall => {
                return crate::effects::smoke::start(self, ram, args);
            }
            op::StartDust..=op::StartBladeSpray => {
                return crate::effects::dust::request(self, ram, op, args);
            }
            op::ColdBreath..=op::FootRings => {
                return crate::effects::frost::request(self, ram, op, args);
            }
            op::StartSpray => crate::effects::spray::start(self, ram, args)?,
            op::SpiritFrame => crate::effects::spirit::frame(ram, &mut self.rng, args)?,
            op::GuardCancel | op::MagicGuard | op::StepGuardEffect => {
                return crate::effects::guard::request(self, ram, op, args);
            }
            op::SelectArmedHold => crate::actors::grab::select_armed_hold(ram, a, b, c)?,
            op::StepThrown => crate::actors::player::carry::flight(ram, a)?,
            op::TryGrab => return crate::actors::grab::attempt(self, ram, args),
            op::GrabHolderReleased | op::GrabTargetReleased => {
                return crate::actors::grab::released(ram, op, a, b);
            }
            op::AttackBody..=op::HeldImpact => {
                return crate::bodies::shot::request(self, ram, op, args);
            }
            op::GunFire..=op::GunHit => {
                return crate::effects::gun::request(self, ram, op, args);
            }
            op::ItemLight => crate::effects::impact::start(self, ram, ram.read(a)?)?,
            op::CreateEnchant => {
                return crate::effects::enchant::create(self, ram, 0, 0, a, b != 0);
            }
            op::ChangeEnchant => crate::effects::enchant::fade(ram, a, 30)?,
            op::StartWave => crate::effects::blast::columns::wave(self, ram, ram.read(a)?)?,
            op::StartRock => return crate::effects::blast::columns::rock(self, ram, ram.read(a)?),
            op::StartSpout => return crate::effects::blast::columns::spout(self, ram, args),
            op::StartMagicSpark => {
                return crate::effects::blast::spark::start(self, ram, ram.read(a)?);
            }
            op::StartMagicCircle => {
                return crate::effects::blast::spark::circle(self, ram, ram.read(a)?);
            }
            op::StartFireBurst => crate::effects::blast::bursts::start(self, ram, ram.read(a)?)?,
            op::CreateSphere => {
                return crate::effects::sphere::request(self, ram, args);
            }
            op::HadouOrb..=op::HadouFrame => {
                return crate::effects::hadou::request(self, ram, op, args);
            }
            op::BreathManager | op::BreathFrame => {
                return crate::effects::breath::request(self, ram, op, args);
            }
            op::StartArrowFire => {
                return crate::effects::arrow::start(ram, &mut self.pool, &mut self.tasks, args);
            }
            op::StartRiver => self.start_river(ram, crate::river::Layer::Channel)?,
            op::PlaceFlames..=op::StartCampfire => {
                return crate::flames::request(self, ram, op, args);
            }
            op::StartPoisonBody => {
                return self
                    .bodies
                    .start_poison(ram, &mut self.pool, &mut self.tasks, args);
            }
            op::StepPoisonBody => {
                return self
                    .bodies
                    .step_poison(ram, &mut self.actors, &self.blood, args);
            }
            op::OppositeMotion => {
                let [resources, projection] = ram.read::<[u32; 2]>(c)?;
                let offset = crate::model::motion::opposite(ram, a, b, resources, projection)?;
                ram.write(c + 8, bytemuck::bytes_of(&offset))?;
            }
            op::StartOffset..=op::FallMotion => {
                crate::actors::fall::movement(ram, &mut self.collision, op, args)?
            }
            op::ClearFloor..=op::EventFloor => {
                return self.collision.actor_floor(ram, &self.terrain, op, args);
            }
            op::StageOverlay => {
                return Ok(u32::from(crate::actors::hud::visible(
                    self.tasks.gameplay_suspended(),
                    args,
                )));
            }
            op::GaugeMeter..=op::GaugeIncreaseDraw => {
                self.hud
                    .run(ram, &mut self.graphics.queue, &mut self.rng, op, args)?
            }
            op::CreateGauge..=op::StepDecrease => {
                return self
                    .actors
                    .gauge(ram, &mut self.tasks, &mut self.pool, op, args);
            }
            op::StepCord => crate::effects::cord::run(ram, args)?,
            op::StartPuppets..=op::StepPuppetHandle => {
                return crate::effects::puppet::request(self, ram, op, args);
            }
            op::StartEnemyPair => {
                return self
                    .actors
                    .start_enemy_pair(ram, &mut self.pool, &mut self.tasks, args);
            }
            op::KaguraMist => {
                return crate::effects::kagura::run(ram, &mut self.rng, &self.files.flares, args);
            }
            op::TryJoint => {
                return self.actors.try_joint(
                    ram,
                    &mut self.collision,
                    &mut self.pool,
                    &mut self.tasks,
                    &self.files.joint,
                    args,
                );
            }
            op::JointPlayer | op::JointTarget => {
                return crate::actors::stealth::joint::find(
                    ram,
                    a,
                    (op == op::JointPlayer).then_some(b),
                );
            }
            op::JointScene => {
                use crate::actors::stealth::joint::playback::Cast;
                let cast = if d == 0 {
                    Cast::Players(&mut self.joint_effects)
                } else {
                    Cast::Enemies(&mut self.rng)
                };
                return self.actors.joint_scene(
                    ram,
                    &mut self.pool,
                    &mut self.tasks,
                    &self.files.rig,
                    cast,
                    args,
                );
            }
            op::JointMist => return self.joint_effects.run(ram, &mut self.rng, args),
            op::JointAction => {
                return crate::actors::stealth::joint::playback::action(ram, &self.files.rig, args);
            }
            op::AirEvents => self.files.air.tracks.bind(ram, a)?,
            op::ComboTracks => {
                self.files.combo_tracks.bind(ram, a)?;
                ram.write(b, &self.files.combo_windows)?;
            }
            op::StrideEvents => {
                self.files.strides.bind(ram, a)?;
                ram.write(b, &self.files.projectiles)?;
                ram.write(c, &self.files.cues.windows)?;
                crate::actors::frame::bind_cues(ram, d, &self.files.cues, &self.files.profiles)?;
            }
            op::ActorBase => return Ok(crate::actors::shape::base(ram, a)?.to_bits()),
            op::ActorShape => crate::actors::shape::update(ram, a)?,
            op::ResolveContacts => self.bodies.resolve(ram, a, b != 0, c != 0)?,
            op::PlayerTick => {
                return crate::actors::player::update::step(
                    ram,
                    &self.files.rig,
                    &self.lights,
                    &self.bodies,
                    &mut self.tools,
                    self.loading.unarmed,
                    args,
                );
            }
            op::StagePad..=op::EquipmentDrain => {
                return crate::actors::player::controls::step(
                    ram,
                    op,
                    args,
                    &self.tools.tweaks,
                    self.navigation.basis(),
                );
            }
            op::InitCommands => crate::actors::player::commands::reset(ram, a, b)?,
            op::CommandCamera => {
                return Ok(crate::actors::player::commands::camera(ram, a)?.to_bits());
            }
            op::RemapButtons => {
                let layout = crate::input::movement_layout(ram.read(b)?, &self.tools.tweaks);
                return crate::input::remap(a, layout);
            }
            op::HasAction => return Ok(crate::actors::actions::available(ram, a, b, c)?.into()),
            op::RetireHeld => crate::items::world::retire_held(ram, a)?,
            op::ResumeLow => crate::actors::actions::resume_low(ram, a)?,
            op::ResetAim => crate::actors::player::view::reset(ram, a, b, c)?,
            op::BindCameraSubject => crate::actors::player::view::bind(ram, a, b, c, d)?,
            op::RestoreCameraSubject => crate::actors::player::view::restore(ram, a)?,
            op::PlayerViewLock => crate::actors::player::view::lock(ram, a, b, c != 0)?,
            op::NewPlayerCamera..=op::ScreenProjection => {
                return crate::camera::request(self, ram, op, args);
            }
            op::CameraState => return Ok(crate::actors::player::view::state(ram, a)? as u32),
            op::TurnToward => crate::actors::target::turn_toward(ram, a, b != 0)?,
            op::RelativeHitAngle => {
                return Ok(crate::actors::target::relative(
                    f32::from_bits(a),
                    f32::from_bits(b),
                    f32::from_bits(c),
                )
                .to_bits());
            }
            op::AttackOwner => return crate::actors::player::hit::credit::owner(ram, a),
            op::RecordActorHit => {
                crate::actors::player::hit::credit::record(ram, a, b, c & 1 != 0, ram.read(d)?)?
            }
            op::ApplyDamage..=op::HitRecoil => {
                return crate::actors::damage::request(self, ram, op, args);
            }
            op::ApplyHitReaction => {
                crate::actors::player::hit::credit::apply(ram, a, b, c, ram.read(d)?)?
            }
            op::HookVelocity..=op::MoveLaunched => {
                crate::actors::player::hit::request(ram, op, args)?
            }
            op::CancelWeapon => {
                return Ok(crate::actors::player::projectile::bow::cancel(ram, a)?.into());
            }
            op::RestoreBow => {
                return crate::actors::player::projectile::bow::restore(ram, a, b != 0, c);
            }
            op::RestoredBow => crate::actors::player::projectile::bow::restored(ram, a, b, c != 0)?,
            op::ResetAction..=op::QueuedCommand
            | op::UseProjectile..=op::EquipMotion
            | op::HookedActor..=op::AyameWrathVictim => {
                let gait = if matches!(op, op::PlayerMove | op::PlayerFree) {
                    self.input
                        .gait(ram.read(a + 915)?, self.tools.tweaks.walk_threshold)
                } else {
                    None
                };
                return crate::actors::player::step(self, ram, gait, op, args);
            }
            op::FallAttachment => crate::actors::air::visibility(ram, a)?,
            op::JumpMotion => crate::actors::air::steer::advance(ram, args)?,
            op::DualButtonSkill => {
                return Ok(u32::from(crate::actors::air::steer::dual(ram, a, b)?));
            }
            op::PlayerFall..=op::WallJumpBack => {
                return crate::actors::air::Air {
                    bodies: &self.bodies,
                    scripts: &self.files.air,
                    ram,
                    stage: &mut self.collision,
                    terrain: &self.terrain,
                    actors: &mut self.actors,
                    rig: &self.files.rig,
                }
                .step(op, args);
            }
            op::GrappleStatus..=op::WaitGrapple => {
                return crate::items::grapple::update(ram, op, args);
            }
            op::LooseGrapple..=op::TightGrapple => {
                crate::items::grapple::draw(ram, op, args)?;
            }
            op::MoveItem => {
                return crate::items::motion::request(
                    ram,
                    &mut self.collision,
                    &self.terrain,
                    args,
                );
            }
            op::ItemHeading..=op::ItemPulse => {
                return crate::items::aim::request(
                    ram,
                    &mut self.collision,
                    &self.terrain,
                    op,
                    args,
                );
            }
            op::CharmContact..=op::CharmRetire => {
                return crate::items::charm::request(
                    ram,
                    &mut self.collision,
                    &self.terrain,
                    op,
                    a,
                    b,
                );
            }
            op::ActorDamageCategory => {
                return Ok(crate::actors::actor_damage_category(a as i16).into());
            }
            op::CanPickup..=op::CollectWorldItem => {
                return crate::items::pickup::request(ram, op, args);
            }
            op::PickupRestriction => return Ok(crate::items::pickup_restriction(a as i32)),
            op::TerrainMove..=op::DropLedge => {
                return crate::actors::movement::step(
                    ram,
                    &mut self.collision,
                    &mut self.terrain,
                    &self.files,
                    &mut self.rng,
                    op,
                    args,
                );
            }
            op::AlignCover..=op::EnterCover => {
                return crate::actors::player::cover::request(
                    ram,
                    &mut self.collision,
                    &self.terrain,
                    op,
                    args,
                );
            }
            op::StartKick => return crate::actors::kick::prepare(ram, &self.bodies, args),
            op::StepKick => {
                return crate::actors::kick::step(
                    ram,
                    &mut self.actors,
                    &mut self.collision,
                    &self.files.rig,
                    args,
                );
            }
            op::ChainMovement..=op::ReverseAttack => {
                return crate::actors::chain::request(ram, op, args);
            }
            op::OffsetHeading..=op::StickTurn => {
                return crate::actors::target::request(ram, &self.bodies, op, args);
            }
            op::StealthClass => return crate::actors::stealth::selection::class(ram, a, b),
            op::PrepareVictim => {
                return crate::actors::stealth::attempt::prepare(ram, args);
            }
            op::SelectVictim => {
                return crate::actors::stealth::attempt::choose(
                    ram,
                    &mut self.collision,
                    &self.terrain,
                    args,
                );
            }
            op::SoloStealth => {
                self.actors
                    .solo_stealth(ram, &mut self.tasks, &mut self.pool, args)?
            }
            op::HealAttacker => crate::actors::stealth::monitor::heal(ram, &mut self.rng, args)?,
            op::StealthEffect => {
                return self
                    .actors
                    .stealth_effect(ram, &self.files, &mut self.rng, args);
            }
            op::GroundStealth..=op::StealthRecovery => {
                return crate::actors::stealth::recover::run(
                    ram,
                    &self.files.rig,
                    &mut self.files.stealth,
                    (&mut self.collision, &self.terrain),
                    op,
                    args,
                );
            }
            op::LinkActors => crate::actors::stealth::link(ram, a, b)?,
            op::StealthEntry => return self.files.stealth.begin(ram, args),
            op::VictimClip => return self.files.stealth.select(ram, args),
            op::StepVictim => return crate::actors::stealth::step(ram, a, b != 0),
            op::RecordNoise => crate::enemy::noise::record(ram, a, b != 0, c, f32::from_bits(d))?,
            op::StepSound => return self.footstep(ram, args),
            op::ActorVoice => return self.voice(ram, args),
            op::XRay | op::StepXRay | op::AimMarker => {
                return crate::effects::xray::request(self, ram, op, args);
            }
            op::Heart | op::StepHeart => {
                return crate::effects::heart::request(self, ram, op, args);
            }
            op::MaterialEffect | op::FootContact | op::FootSpark => {
                return crate::effects::contact::request(self, ram, op, args);
            }
            op::ActorFrame => {
                let guard = if self.files.stealth.execution_victim(ram, a, b)? {
                    Some(self.tools.tweaks.executions.decapitation)
                } else {
                    None
                };
                return crate::actors::frame::play(
                    ram,
                    &mut self.rng,
                    &self.files.impacts,
                    self.files
                        .stealth
                        .threshold(b, self.tools.tweaks.stealth_heads),
                    guard,
                    self.files.rig.player_motion(ram, a)?.and_then(|m| m.power),
                    args,
                );
            }
            op::ActorSerial..=op::NegativeUpdate => return self.actors.request(ram, op, args),
            op::InsideLight..=op::StageLights | op::ResetLights..=op::EventLights => {
                return self.illumination(ram, op, args);
            }
            op::EnemyLayer..=op::EnemyAlert => return self.enemy(ram, op, args),
            op::PlayRole..=op::ResumeRole => {
                return crate::events::performance::request(self, ram, op, args);
            }
            op::ReleaseSceneProp..=op::PropLight => {
                return crate::events::props::request(self, ram, op, args);
            }
            op::StoryReset..=op::StoryExit => {
                return crate::events::handoff::request(self, ram, op, args);
            }
            op::StoryBlackout..=op::PlayScene => {
                return crate::events::playback::request(self, ram, op, args);
            }
            op::EventStart..=op::EventGate => {
                return self.events.request(&self.files.events, ram, op, args);
            }
            op::ReadBindings..=op::LoadStage => {
                return crate::terrain::stream::request(self, ram, op, args);
            }
            op::MountScene..=op::StageReady => {
                return crate::terrain::scene::request(self, ram, op, args);
            }
            op::SwitchAreas => {
                let list = self
                    .files
                    .areas(a)?
                    .maps
                    .changes
                    .get(b as usize)
                    .ok_or("Missing RFD room change")?;
                return self.areas.change(ram, list, c, d);
            }
            op::EndTransition..=op::Relocate => {
                return crate::areas::change::request(&self.files, ram, op, args);
            }
            op::AreaDirectory..=op::AreaEmpty => {
                return self.areas.request(&self.files, ram, op, args);
            }
            op::BodyLists | op::BodyActor | op::BodySecondary => {
                return self.bodies.lists(ram, &mut self.pool, op, args);
            }
            op::InitBody | op::BodyStagger..=op::BodyPlayer | op::BodyFind..=op::BodyPass => {
                return self.bodies.request(
                    &mut self.collision,
                    &self.flames.lists,
                    ram,
                    op,
                    args,
                    self.actors.swings.as_mut().map(|s| &mut s[..]),
                );
            }
            op::BeginCollision => {
                let data = self.files.stage(a)?;
                self.collision.load(data.size);
                ram.write(b, bytemuck::bytes_of(&[data.offset, data.size]))?;
            }
            op::StageMaterial..=op::QuerySurface => {
                return self
                    .collision
                    .surface_request(&self.files, &self.terrain, ram, op, args);
            }
            op::ReleaseCollision..=op::ActorSight | op::DisableGroup..=op::BodyRadius => {
                return self.collision.request(ram, op, args);
            }
            op::PlayerBox | op::StageBox => {
                return self.terrain.passage(&self.files.regions, ram, op, args);
            }
            op::GardenMask..=op::ActiveArea => {
                return self.region_query(ram, op, args);
            }
            op::WaterRegion => return self.terrain.water(ram, &self.files.regions.shallows, args),
            op::SetTerrain..=op::ClipRadius => return self.terrain.request(ram, op, args),
            op::Seed => self.rng.0 = self.tools.challenge.as_ref().map_or(a, |c| c.rules.seed),
            op::WhistleDog => return self.whistle_dog(ram, a, b, c != 0),
            op::PlaceEnemy..=op::DestroyEnemy => return self.roster(ram, op, a, b),
            op::CharacterEffects => self.character_effects(ram, a, b, c != 0)?,
            op::ArmEffect | op::ArmSpark | op::StepArmEffect | op::StepArmSpark => {
                return crate::effects::arm::request(self, ram, op, args);
            }
            op::Fuse..=op::StepCutFade => {
                return crate::effects::fuse::request(self, ram, op, args);
            }
            op::DamageEffect..=op::StepCutLightning => {
                return crate::effects::damage::request(self, ram, op, args);
            }
            op::SecondAura..=op::StepHeadEffect => {
                return crate::effects::aura::request(self, ram, op, args);
            }
            op::CreateEyes | op::StepEyes => {
                return crate::effects::eyes::request(self, ram, op, args);
            }
            op::CreatePlayer..=op::ClearSkills => return self.player_task(ram, op, args),
            op::LoadPlayer => return self.load_player(ram, a, b, c),
            op::ActivateEnemy => return self.activate_enemy(ram, a, b, c),
            op::ClearCollected => crate::items::pickup::set_funds(ram, a, b, 0)?,
            op::MeasureAnchor => return self.measure_anchor(ram, a, b),
            op::BindState => self.layout = ram.read(a)?,
            op::RandomInt => return Ok(self.rng.next() as u32),
            op::RandomUnit => return Ok(self.rng.unit().to_bits()),
            op::RandomBelow => return Ok(self.rng.below(a as i32) as u32),
            op::SetFog | op::StageEnvironment => {
                return crate::graphics::environment::request(ram, op, args);
            }
            op::ControlLock => {
                return crate::campaign::process::revive::control_lock(ram, a, b, c == 1);
            }
            op::StartMaps..=op::RememberCheckpoint => {
                return crate::map::request(self, ram, op, args);
            }
            op::PauseObjective => return crate::input::console::objective(self, ram, a),
            op::StartRoll | op::StepRoll => {
                return crate::results::credits::request(self, ram, op, args);
            }
            op::Score..=op::StepReward => {
                return crate::results::request(self, ram, op, args);
            }
            op::StartRoster | op::LoadRoster | op::StepRoster | op::StepRosterPart => {
                return crate::menu::multiplayer::request(self, ram, op, args);
            }
            op::StartOptions | op::StepOptions | op::StepOptionSound => {
                return crate::menu::options::request(self, ram, op, args);
            }
            op::StartTutorial | op::StepTutorial => {
                return crate::menu::tutorial::request(self, ram, op, args);
            }
            op::StepPaper => return crate::menu::paper::step(self, ram, args[0]),
            op::HeroLayer | op::StepHeroLayer => {
                return crate::effects::portraits::request(self, ram, op, args);
            }
            op::StartWindows => return crate::effects::windows::start(self, ram, a, b),
            op::StartHeroes | op::StepHeroes => {
                return crate::menu::heroes::request(self, ram, op, args);
            }
            op::StartMissionMap..=op::StepPreview => {
                return crate::menu::mission::request(self, ram, op, args);
            }
            op::SpawnWorld..=op::ReleaseHeld => return crate::items::spawn::request(ram, op, args),
            op::InitWorldItem..=op::BeginWorldItem => {
                return crate::items::lifetime::request(ram, &mut self.actors, op, args);
            }
            op::OrientShot => crate::items::draw::orient(ram, a, b != 0)?,
            op::InitMotionTrail => crate::effects::trail::initialize(ram, a, b)?,
            op::DrawMotionTrail => crate::effects::trail::draw(ram, args)?,
            op::FlashKey | op::ItemVisible | op::DrawWorldItem | op::DrawWorldKey => {
                return crate::items::draw::view(ram, self, op, args);
            }
            op::StartItemShadows => {
                return crate::items::shadow::create(ram, &mut self.pool, &mut self.tasks, args[0]);
            }
            op::ProjectShadow | op::ReuseShadow => {
                return crate::items::shadow::enqueue(
                    ram,
                    &mut self.collision,
                    &self.terrain,
                    args[0],
                    args[1],
                    op == op::ProjectShadow,
                );
            }
            op::DrawItemShadows => return crate::items::shadow::draw(ram, args),
            op::ItemSupport | op::SettleItem | op::LandKey | op::PlacedItem => {
                return crate::items::settle::settle(
                    ram,
                    &mut self.actors,
                    (&mut self.collision, &self.terrain),
                    op,
                    args,
                );
            }
            op::SpinItem..=op::WaitTossBait => crate::items::settle::wait(ram, op, args)?,
            op::HookPickup => {
                return crate::items::retrieve::catch(ram, a, b, c != 0, ram.read(d)?);
            }
            op::FollowHook => return crate::items::retrieve::follow(ram, &mut self.actors, args),
            op::SelectPickup..=op::EatBait => {
                return crate::actors::pickup::step(ram, &self.files.rig, &mut self.rng, op, args);
            }
            op::ItemMarker..=op::OwnerMoved => {
                return crate::items::attachment::request(
                    ram,
                    &mut self.actors,
                    &mut self.rng,
                    op,
                    args,
                );
            }
            op::HoldItem => return crate::items::hold::hold(ram, &mut self.rng, args),
            op::ItemRebound..=op::StartGrenade => {
                return crate::items::fuse::request(
                    ram,
                    &mut self.actors,
                    &self.bodies,
                    &mut self.rng,
                    op,
                    args,
                );
            }
            op::TriggerPinwheel => {
                if let Some(id) = crate::items::flight::device::trigger(ram, self, args)?
                    && let Some(stance) = self.tools.stances.get_mut(usize::from(id))
                {
                    stance.detonate();
                }
            }
            op::FlashCandidate => return crate::enemy::notice::flash_candidate(ram, args),
            op::FlashVisible => return self.flash_visible(ram, args),
            op::FlashAlert => crate::enemy::notice::flash_alert(ram, a)?,
            op::ActionItem => return Ok(crate::items::flight::spread::action(ram, a)?.into()),
            op::CreateCaltrops | op::UpdateCaltrops => {
                return crate::items::caltrops::request(
                    ram,
                    &mut self.actors,
                    &mut self.rng,
                    op,
                    args,
                );
            }
            op::UpdateEquipment => {
                return crate::items::equipment::update(ram, &mut self.actors, a, b, c != 0);
            }
            op::LoseItems => {
                return crate::items::loss::select(
                    ram,
                    &mut self.rng,
                    &mut self.tasks,
                    &mut self.pool,
                    args,
                );
            }
            op::DropLost | op::DropInventory => {
                return crate::items::loss::release(ram, &mut self.rng, &mut self.actors, op, args);
            }
            op::CreateKaryuContact => return crate::items::contacts::ring(ram, args),
            op::CreateKekkaiContact => return crate::items::contacts::barrier(ram, args),
            op::UpdateKaryuContact..=op::UpdateRangedShot => {
                return crate::items::contacts::update(ram, &mut self.actors, op, args);
            }
            op::MoveRangedShot => {
                let mut motion = crate::items::motion::Motion {
                    stage: &mut self.collision,
                    terrain: &self.terrain,
                    index: b,
                    spacing: f32::from_bits(c),
                };
                return crate::items::contacts::sweep(ram, &mut motion, a, d != 0);
            }
            op::CreateSpread => return crate::items::flight::spread::create(ram, args),
            op::UpdateSpread => crate::items::flight::spread::group(ram, &mut self.rng, args)?,
            op::HookOut | op::HookIn | op::HookWave => {
                crate::items::flight::hook::strip(ram, op, args)?
            }
            op::InitPinwheelBlade..=op::PosePinwheel => {
                return crate::items::flight::pinwheel::blade(
                    ram,
                    &mut self.rng,
                    self.files.rig.tables.axes,
                    op,
                    args,
                );
            }
            op::ThrowItem..=op::StopHook => {
                return crate::items::flight::update(
                    ram,
                    &mut self.actors,
                    &self.bodies,
                    &mut self.rng,
                    (
                        &mut self.collision,
                        &self.terrain,
                        self.files.rig.tables.axes,
                    ),
                    op,
                    args,
                );
            }
            op::FinishWorldItem => self.finish_world_item(ram, args)?,
            op::StartStageItems..=op::DropLoadout => {
                return crate::items::placements::request(
                    ram,
                    &self.files.missions,
                    &mut self.actors,
                    &mut self.rng,
                    self.tools.challenge.as_deref(),
                    op,
                    args,
                );
            }
            op::CreateItemManager => {
                return crate::items::manager::create(ram, &mut self.pool, &mut self.tasks, args);
            }
            op::BeginItems..=op::FinishItemSound => {
                return crate::items::manager::request(ram, &mut self.rng, op, args);
            }
            op::DispatchItem => return self.dispatch_item(ram, args),
            op::ResetDoorLocks => crate::items::dispatch::reset_locks(ram, a)?,
            op::StartItemRoom..=op::StepItemRoom => {
                return crate::items::room::request(self, ram, op, args);
            }
            op::ItemDefinitions => {
                crate::items::bridge::definitions(ram, &self.files.item_definitions, args)?
            }
            op::ItemTables..=op::GrantItems => {
                return crate::items::bridge::request(&mut self.tools, ram, op, args);
            }
            op::MissionStage..=op::SaveSkills => return crate::campaign::request(ram, op, args),
            op::WarningLayouts..=op::ClosePrompt => {
                return crate::graphics::dialog::request(self, ram, op, args);
            }
            op::HasPair..=op::ChoosePort => {
                return crate::input::console::step(self, ram, op, args);
            }
            op::Vibrate..=op::StopVibration => return self.input.request(ram, op, args),
            op::ActiveModel => return Ok(self.tools.active_model(ram, self.layout, a)?.into()),
            op::Undetected => return Ok(self.tools.tweaks.stealth.into()),
            op::Failure => return Err(format!("RFD: {} ({b:#x})", ram.string(a)?)),
            op::InitLanguages | op::RegionalEffects | op::ApplySettings => {
                return crate::save::settings(ram, &mut self.audio, op, args);
            }
            op::NewGame..=op::UpdateTransfer => {
                return self
                    .save
                    .request(ram, &mut self.graphics.queue, &self.files.hud, op, args);
            }
            op::Read..=op::UpdateFileRead => {
                return self
                    .files
                    .request(ram, &mut self.pool, &mut self.tasks, op, args);
            }
            op::OpenArchive..=op::UnpackEntry => {
                return self.files.archive_command(ram, &mut self.pool, op, args);
            }
            op::LoadTextures => {
                return Ok(u32::from(self.load_group(ram, &ram.string(a)?, b != 0)?));
            }
            op::ReleaseTextures => self.release_group(ram, &ram.string(a)?)?,
            op::OpenArea => return crate::model::stage::load::open(self, ram, args),
            op::CloseArea => return crate::model::stage::load::close(self, ram, a),
            op::HeapInit => {
                let start = self.models.reserve(ram, a, b)?;
                return self.graphics.request(ram, op, [start, b, c, d]);
            }
            op::HeapAllocate..=op::SubmitIndicator => return self.graphics.request(ram, op, args),
            op::ModelPaths => {
                return crate::model::requests::bind_paths(
                    ram,
                    &self.files.resources.catalog,
                    args,
                );
            }
            op::BootVideo..=op::PauseTask => {
                return crate::application::request(self, ram, op, args);
            }
            op::Exit => self.exit = true,
            op::MoviePaths..=op::MovieClose => {
                return self.playback.request(
                    &mut self.files,
                    &mut self.pool,
                    &mut self.graphics,
                    ram,
                    op,
                    args,
                );
            }
            op::StartAmbient => {
                self.ambience = crate::audio::ambient::Ambience::start(
                    &self.files.places,
                    a as usize,
                    b as i32,
                    c as i32,
                );
                self.ambience
                    .register(ram, &mut self.tasks, &mut self.pool, d)?;
            }
            op::UpdateAmbient => {
                return self.ambience.step(
                    ram,
                    &self.files.places,
                    &mut self.audio,
                    &mut self.rng,
                    a,
                    b,
                );
            }
            op::StopAmbient => self.ambience = Default::default(),
            op::CommonBank..=op::ClearBanks => {
                return self.audio.bank_command(
                    &mut self.pool,
                    &mut self.files,
                    ram,
                    op,
                    args,
                    crate::audio::Cast::new(&self.tools, ram.read(self.layout.stage)?),
                );
            }
            op::InitSongs..=op::VolumeSetting | op::ListenerMode..=op::AudioTime => {
                return self
                    .audio
                    .request(&mut self.files, &mut self.pool, ram, op, args);
            }
            _ => return Err(format!("Invalid RFD host operation {op}")),
        }
        Ok(0)
    }
}

#[test]
fn extra_draws_restore_overlapping_device_writes_even_on_error() {
    let mut bytes = [1; 128];
    let mut pages = [Some(Arc::from(bytes.as_slice()))];
    let mut ram = Memory::Tracked {
        bytes: &mut bytes,
        pages: &mut pages,
    };
    let result: Result<()> = ram.preview(|memory| {
        memory.write(4, &[2; 24])?;
        memory.copy(8, 2, 40)?;
        assert_eq!(memory.read::<u8>(12)?, 2);
        memory.write(127, &[3; 2])
    });
    assert!(result.is_err());
    assert_eq!(bytes, [1; 128]);
    assert!(pages[0].is_some());
}
