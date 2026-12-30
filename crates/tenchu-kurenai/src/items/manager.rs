//! Item task list. The frame phase resets hit testing before the oldest
//! task runs. Even the callbacks named "draw" can change collision state.
mod hook;
mod incense;
mod tether;
pub use hook::{Anchor, Rope};
mod arrow;
mod attachment;
mod bees;
pub use bees::{Bee, Swarm};
mod bolt;
mod bombs;
mod caltrops;
mod distance;
mod drops;
mod fireworks;
mod flight;
mod guns;
mod kunai;
mod lures;
mod mask;
mod mines;
mod mouse;
mod projectile;
mod spear;
mod spread;
mod sticky;
mod support;
pub(crate) use projectile::sight_hit;
mod pickup;
mod placement;
mod render;
use super::physics::{Body, DEEP_WATER, GROUND};
use crate::{
    Stage,
    character::Character,
    combat::{Combat, Hit, Opponent},
    mission::{HitEvent, Mission},
    player::Player,
    random::Random,
};
use glam::Vec3;
pub use render::ItemModel;
use tenchu_assets::Result;

const FIRST_ITEM: usize = 0x1000000;
const CAPACITY: usize = 128;

// GetItemTask leaves the vector at offset 0x570 intact. A tether returning
// on its first hit reads the saved height before storing a launch point.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct FreeSlot {
    id: usize,
    code: i16,
    owner: Option<usize>,
    work: Vec3,
    distance: f32,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Manager {
    pub swarms: Vec<Swarm>,
    hive_active: bool,
    pub(crate) mask_active: bool,
    pub items: Vec<Item>,
    pub eye: Vec3,
    pub(crate) camera_target: Vec3,
    arrow_count: u8,
    clear_arrow: bool,
    rice: lures::Rice,
    incense: [Option<usize>; 8],
    free: Vec<FreeSlot>,
    loader: Option<placement::Loader>,
    pub colored_rice: u8,
    pub phase: u8,
    pub hit_phase: u8,
    pub sound_delay: [i16; 8],
    pub fireworks_frames: i16,
    pub fireworks_source: Vec3,
    pub whistle: u16,
    pub delete_timer: i8,
    pub delete_all: bool,
    pub model_loading: bool,
}

impl Default for Manager {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            swarms: Vec::new(),
            hive_active: false,
            mask_active: false,
            eye: Vec3::ZERO,
            camera_target: Vec3::ZERO,
            arrow_count: 0,
            clear_arrow: false,
            rice: Default::default(),
            incense: [None; 8],
            loader: None,
            free: (FIRST_ITEM..FIRST_ITEM + CAPACITY)
                .rev()
                .map(|id| FreeSlot {
                    id,
                    code: 0,
                    owner: None,
                    work: Vec3::ZERO,
                    distance: 0.,
                })
                .collect(),
            colored_rice: 0,
            phase: 0,
            hit_phase: 0,
            sound_delay: [0; 8],
            fireworks_frames: 0,
            fireworks_source: Vec3::ZERO,
            whistle: 0,
            delete_timer: 0,
            delete_all: false,
            model_loading: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
enum State {
    #[default]
    Initialize,
    MapInit,
    Stationary,
    PickingUp,
    KickedRice,
    Mask,
    MaskGrab,
    MaskFire,
    Top,
    Expiring,
    Dummy,
    Snorkel,
    Held,
    HookFlight,
    HookWait,
    HookPull,
    RopeReturn,
    Release,
    Falling,
    StickyFall,
    Drop,
    DropBound,
    DropStay,
    Knocked,
    Reflected,
    Spread,
    Caltrops,
    Explosion,
    Bound,
    Stay,
    Water,
    Kill,
    WeaponDrop(usize),
    Spear(spear::Spear),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Draw {
    #[default]
    None,
    Dummy,
    Fuse,
    Smoke,
    Rolling,
    Bone,
    Remote,
    Firecracker,
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Item {
    pub id: usize,
    pub owner: Option<usize>,
    #[serde(skip)]
    pub(crate) temporary: bool,
    pub stored_code: i16,
    pub stored_count: i16,
    pub code: i16,
    pub mode: u8,
    pub hit_target: Option<usize>,
    pub rice_color: Option<[u8; 3]>,
    blast_radius: f32,
    firework_distance: f32,
    pub rocket_position: Vec3,
    loop_group: u8,
    distance: distance::Distance,
    mouse_speed: f32,
    travel: f32,
    pub spin: f32,
    blade: spread::Blade,
    children: Vec<usize>,
    pub child_index: u8,
    parent: Option<usize>,
    pub(crate) scatter_requested: bool,
    settled: bool,
    live: usize,
    cluster_height: f32,
    arc_phase: f32,
    drift: f32,
    speed_scale: f32,
    pub aim_point: Option<Vec3>,
    pub effect_position: Vec3,
    pub body: Body,
    pub frames: i16,
    pub speed: f32,
    pub alpha: f32,
    pub visible: bool,
    culled_attachment: bool,
    moving_shadow: bool,
    pub angles: Vec3,
    pub rope: Option<Rope>,
    pub attached_bone: usize,
    pub local_position: Vec3,
    pub user_action: i32,
    pub bounce_count: i16,
    break_frames: u8,
    bounce_speed: f32,
    bounce_velocity: f32,
    drop_facing: f32,
    direction: Vec3,
    drag: f32,
    gravity: f32,
    state: State,
    step: i16,
    draw: Draw,
}

impl Item {
    fn active_dummy(&self) -> bool {
        self.code == 0x2735
            && self.mode == 0
            && self.state != State::Kill
            && self.body.flags & 0x4000 == 0
    }

    pub(crate) fn fade_dummy(&mut self) {
        if self.draw == Draw::Dummy {
            self.body.flags |= 0x4000;
        } else {
            // A warp can interrupt NinguInit before MokujinMove enters the hit list.
            self.state = State::Kill;
        }
    }

    fn attached(&self) -> bool {
        self.state == State::Held
            || self.rope.is_some()
            || self.active_dummy()
            || self.state == State::Release && matches!(self.code, 0x273a | 0x2748)
    }

    fn sound_event(&self, id: u16) -> HitEvent {
        HitEvent::Sound(self.id, id, self.body.position)
    }
}

impl Manager {
    pub fn item(&self, id: usize) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    // DelItemTask only unlinks the task. A delayed hit can still sample its
    // category and owner until a new item reuses this slot.
    pub(crate) fn damage_source(&self, id: usize) -> Option<Opponent> {
        if let Some(item) = self.item(id) {
            return Some(item.opponent());
        }
        let slot = self.free.iter().find(|s| s.id == id && s.code != 0)?;
        Some(Opponent {
            id,
            category: slot.code,
            owner: slot.owner,
            ..Default::default()
        })
    }

    pub fn item_mut(&mut self, id: usize) -> Option<&mut Item> {
        self.items.iter_mut().find(|item| item.id == id)
    }

    // ChangeNinguAction writes an update pointer, not the list entry.
    // The actor finishes its motion even if Item_AllDelete has already
    // unlinked this slot. A new allocation for another actor is separate.
    pub(crate) fn action_item(
        &mut self,
        actor: usize,
        slot: Option<usize>,
    ) -> Result<Option<&mut Item>> {
        let id = slot.ok_or("No Kurenai item assigned to action")?;
        let Some(index) = self.items.iter().position(|i| i.id == id) else {
            if self.free.iter().any(|s| s.id == id && s.code != 0) {
                return Ok(None);
            }
            return Err(format!("Invalid Kurenai action item {id}"));
        };
        let item = &self.items[index];
        if item.state == State::Kill || item.owner != Some(actor) {
            return Ok(None);
        }
        Ok(Some(&mut self.items[index]))
    }

    pub fn dummy(&mut self, owner: usize) -> Result<usize> {
        self.allocate(Some(owner), 0x2735)
    }

    // The slot can be returned to GetItemTask during the three-second
    // wait. Never follow the old pointer into a different actor's dummy.
    pub(crate) fn owned_dummy(&mut self, owner: usize, id: usize) -> Option<&mut Item> {
        self.item_mut(id)
            .filter(|i| i.owner == Some(owner) && i.active_dummy())
    }

    pub fn snorkel(&mut self, owner: usize) -> Result<usize> {
        let id = self.allocate(Some(owner), 0x2779)?;
        self.items.last_mut().unwrap().attached_bone = 7;
        Ok(id)
    }

    pub(crate) fn held(
        &mut self,
        owner: &Character,
        items: &tenchu_assets::kurenai::items::Items,
        code: i16,
        bone: usize,
    ) -> Result<usize> {
        let world = items
            .world
            .get((code - tenchu_assets::kurenai::items::BASE) as usize)
            .ok_or("Unavailable Kurenai item procedure")?;
        let id = self.allocate(Some(owner.id), code)?;
        let item = self.items.last_mut().unwrap();
        item.temporary = owner.inventory.practice_source(code);
        item.attached_bone = bone;
        item.user_action = owner.action;
        item.body.offset = world.body_offset;
        Ok(id)
    }

    fn issuing_actor(&self, owner: Option<usize>) -> Option<usize> {
        // A child task (e.g. 0x272e) may be owned by another item.
        match owner {
            Some(id) if id >= FIRST_ITEM => self.item(id).and_then(|parent| parent.owner),
            _ => owner,
        }
    }

    fn other_hero(&self, issuer: Option<usize>, item: &Item) -> bool {
        use crate::coop::PARTNER;
        matches!(
            (issuer, self.issuing_actor(item.owner)),
            (Some(0), Some(PARTNER)) | (Some(PARTNER), Some(0))
        )
    }

    // The top and mask leave the hit list before their damage runs. A
    // normal arrow lodged in a body has finished using the shooter.
    pub(crate) fn pending_shot(&self, actor: usize) -> bool {
        self.items.iter().any(|item| {
            item.owner == Some(actor)
                && match item.state {
                    State::Spread
                    | State::Release
                    | State::Reflected
                    | State::Knocked
                    | State::Top
                    | State::Mask
                    | State::MaskFire
                    | State::Explosion => true,
                    State::Initialize => item.mode == 15,
                    State::Drop
                    | State::Bound
                    | State::Stay
                    | State::DropBound
                    | State::DropStay => matches!(item.code, 0x2747 | 0x274d | 0x2769 | 0x276a),
                    _ => false,
                }
        })
    }

    // Both callbacks can read their owner after enemy_reset releases the
    // model. The bolt samples the pursued hero's position at descent and
    // the top still draws its random angle at the time of release.
    pub(crate) fn retire_shooter(&mut self, actor: &Character, yaw: f32) {
        for item in self.items.iter_mut().filter(|i| i.owner == Some(actor.id)) {
            match (item.code, item.state) {
                (0x276d, State::Release)
                    if item.child_index == 0 && item.step <= 1 && item.hit_target.is_none() =>
                {
                    item.hit_target = actor.target;
                }
                (0x2768, State::Release | State::Top) => item.drop_facing = yaw,
                _ => (),
            }
        }
    }

    pub(crate) fn interrupt_use(&mut self, actor: usize) {
        // F1 can return to aim before the next item tick. Make the hand
        // callbacks observe the interruption, including every spread child.
        for item in &mut self.items {
            if item.owner == Some(actor)
                && matches!(item.user_action, 0x61 | 0x64)
                && (item.attached()
                    || matches!(
                        item.state,
                        State::Initialize | State::Spread | State::Caltrops
                    ))
            {
                item.user_action = -1;
            }
        }
    }

    fn retire_oldest(&mut self, owner: Option<usize>) {
        let issuer = self.issuing_actor(owner);
        if let Some(old) = self.items.iter().position(|i| {
            // The other player's action still reads this slot until launch
            // or cancellation, and throughout a hook, tether pull or substitution.
            i.body.flags & 0x29 == 0 && !(i.attached() && self.other_hero(issuer, i))
        }) {
            self.items[old].body.flags |= 8;
        }
    }

    fn allocate(&mut self, owner: Option<usize>, code: i16) -> Result<usize> {
        if self.free.len() <= 4 {
            self.retire_oldest(owner);
        }
        let FreeSlot { id, work, .. } = self.free.pop().ok_or("Kurenai item pool full")?;
        self.items.push(Item {
            id,
            owner,
            code,
            body: Body {
                normal: work,
                radius: 10.0,
                ..Default::default()
            },
            ..Default::default()
        });
        Ok(id)
    }
}

// Several projectiles address a player directly after damage or a fall
// has removed that hero from the hit list.
struct HeroTarget {
    id: usize,
    position: Vec3,
    yaw: f32,
    hip: Vec3,
    visible: bool,
}

impl HeroTarget {
    fn new(hero: &Player, visible: bool) -> Self {
        Self {
            id: hero.actor.id,
            position: hero.actor.stage_position,
            yaw: hero.model.rotation.y,
            hip: hero.model.bone_position(1),
            visible,
        }
    }
}

struct Update<'a> {
    stage: &'a Stage,
    total_count: u32,
    primary: &'a HeroTarget,
    partner: Option<&'a HeroTarget>,
    scene_viewer: Option<Vec3>,
    bs04_alive: bool,
    eye: Vec3,
    camera_target: Vec3,
    clear_arrow: &'a mut bool,
    cutscene: bool,
    model_loading: bool,
    swarms: &'a mut Vec<Swarm>,
    hive_active: &'a mut bool,
    incense_change: Option<bool>,
    fireworks_frames: &'a mut i16,
    fireworks_source: &'a mut Vec3,
    rice: &'a mut lures::Rice,
    owner: &'a mut Player,
    selection: &'a mut super::Selection,
    quake: &'a mut crate::camera::Quake,
    particles: &'a mut crate::particles::Effects,
    combat: &'a mut Combat,
    events: &'a mut Vec<HitEvent>,
    random: &'a mut Random,
    phase: &'a mut u8,
    break_probe_used: &'a mut bool,
    sound_delay: &'a mut [i16; 8],
    timer: &'a mut dyn FnMut() -> u16,
}

impl Update<'_> {
    fn hero(&self, id: usize) -> Option<&HeroTarget> {
        if self.primary.id == id {
            Some(self.primary)
        } else {
            self.partner.filter(|p| p.id == id)
        }
    }

    fn visible_partner(&self) -> Option<&HeroTarget> {
        self.partner.filter(|p| p.visible)
    }

    fn spark(&mut self, item: &Item, kind: u16, position: Vec3) {
        if self.sound_delay[3] == 0 {
            self.events.push(item.sound_event(0x2c));
            self.sound_delay[3] = 10;
        }
        self.events.push(HitEvent::GroundEffect { kind, position });
    }

    fn integer(&mut self, n: i32) -> i32 {
        self.random.integer(n, (self.timer)())
    }

    fn fraction(&mut self) -> f32 {
        self.random.fraction((self.timer)())
    }
}

impl Item {
    fn free_slot(&self) -> FreeSlot {
        let work = if let Some(rope) = &self.rope {
            rope.target
        } else if self.code == 0x2747 {
            self.direction
        } else {
            self.body.normal
        };
        FreeSlot {
            id: self.id,
            code: self.code,
            owner: self.owner,
            work,
            distance: self.distance.squared,
        }
    }

    fn hit_phase(&self, ctx: &mut Update) -> bool {
        self.advance_hit(ctx.phase, ctx.combat)
    }

    fn advance_hit(&self, phase: &mut u8, combat: &mut Combat) -> bool {
        *phase = phase.wrapping_add(1);
        if *phase & 3 == 0 {
            return true;
        }
        if let Some(o) = combat.object_mut(Some(self.id)) {
            o.body = Hit::None;
            o.strike.hits[0] = Hit::None;
        }
        false
    }

    fn opponent(&self) -> Opponent {
        Opponent {
            id: self.id,
            category: self.code,
            position: self.body.position,
            owner: self.owner,
            collision_flags: u16::from(self.code == 0x2735),
            radius: self.body.radius,
            ..Default::default()
        }
    }

    fn enter(&mut self, combat: &mut Combat) {
        if self.body.flags & 0x40 != 0 {
            return;
        }
        let mut target = self.opponent();
        target.strike.id = combat.next_id();
        if self.code == 0x2735 {
            target.strike.flags = 0x22140;
        }
        combat.targets.push(target);
        self.body.flags |= 0x40;
    }

    fn remove(&mut self, combat: &mut Combat) {
        if self.body.flags & 0x40 != 0 {
            combat.targets.retain(|o| o.id != self.id);
            self.body.flags &= !0x40;
        }
    }

    fn dummy_move(&mut self, stage: &Stage) {
        let hit = self.body.advance(stage, &mut self.speed, 0.5, 0.06);
        self.visible = true;
        if hit & GROUND != 0 {
            self.state = if hit & DEEP_WATER != 0 {
                State::Water
            } else {
                State::Stay
            };
            self.step = 0;
        } else if hit != 0 {
            self.state = State::Bound;
            self.step = 0;
        }
    }

    fn update(&mut self, ctx: &mut Update) -> Result<()> {
        let owner = &ctx.owner.actor;
        let stage = ctx.stage;
        match self.state {
            _ if self.egg_impact() => self.egg(ctx.model_loading),
            State::Release if matches!(self.code, 0x273a | 0x2748) => self.tether(ctx),
            State::RopeReturn => self.tether_return(ctx),
            State::Held if self.code == 0x2710 => self.hook(ctx),
            State::HookFlight | State::HookWait | State::HookPull => self.hook(ctx),
            State::Held if matches!(self.code, 0x2718 | 0x271f | 0x2722 | 0x2736 | 0x2745) => {
                self.planting(ctx)
            }
            State::Held => self.held(ctx),
            State::Spear(mut shaft) => {
                shaft.tick(self, ctx);
                self.state = State::Spear(shaft);
            }
            State::Mask | State::MaskGrab => self.mask(ctx),
            State::MaskFire => self.mask_fire(ctx),
            State::Top => self.top(ctx),
            State::Stay | State::Bound | State::DropStay | State::DropBound
                if self.code == 0x2769 =>
            {
                self.state = State::MaskFire;
                self.step = 0;
            }
            State::Stay | State::Bound | State::DropStay | State::DropBound
                if self.code == 0x2768 =>
            {
                ctx.spark(self, 0x69, self.body.position);
                self.body.flags |= 0x200008;
            }
            State::Reflected | State::Release if matches!(self.code, 0x2742 | 0x276e | 0x2772) => {
                self.spread_blade(ctx)
            }
            State::Release | State::Reflected | State::Knocked | State::Drop
                if matches!(self.code, 0x276c..=0x276e) =>
            {
                self.bolt(ctx)
            }
            State::Bound | State::Stay if matches!(self.code, 0x276c..=0x276e) => {
                self.shuriken_effect(ctx, 0x68);
                self.body.flags |= 8;
            }
            State::Release | State::Reflected | State::Knocked if self.code == 0x2771 => {
                self.machine_gun(ctx)
            }
            State::Bound | State::Stay | State::DropBound | State::DropStay
                if self.code == 0x2771 =>
            {
                ctx.events.push(HitEvent::GroundEffect {
                    kind: 0xa0,
                    position: self.body.position,
                });
                self.body.flags |= 8;
            }
            State::Release | State::Reflected | State::Knocked if self.code == 0x276a => {
                self.explosive_kunai(ctx)?
            }
            State::Stay | State::Bound | State::DropStay | State::DropBound
                if self.code == 0x276a =>
            {
                self.state = State::Explosion;
                self.step = 0;
            }
            State::Explosion if self.code == 0x276a => self.kunai_blast(ctx),
            State::Release if self.code == 0x2780 => self.paralysis_kunai(ctx),
            State::Stay if matches!(self.code, 0x2742 | 0x2772) => self.blade_stay(ctx),
            State::Bound | State::Stay if matches!(self.code, 0x2717 | 0x276b | 0x2770) => {
                ctx.spark(self, 0x69, self.body.position);
                self.body.flags |= 0x200008;
            }
            State::Release | State::Bound if matches!(self.code, 0x271b | 0x272f) => {
                self.attach_flight(ctx)
            }
            State::Drop | State::Knocked if self.code == 0x272f => self.attach_flight(ctx),
            State::Stay if self.code == 0x272f => self.sticky_stay(ctx),
            State::Explosion if self.code == 0x272f => self.sticky_blast(ctx),
            State::Stay if self.code == 0x271b => self.bell(ctx),
            State::Knocked if self.code == 0x271b => self.projectile(ctx),
            State::Release | State::Drop | State::Knocked | State::Reflected
                if matches!(self.code, 0x2765 | 0x274d) =>
            {
                self.arrow(ctx)
            }
            State::Bound | State::Stay if self.code == 0x2765 => self.arrow_stay(ctx),
            State::Bound | State::Stay if self.code == 0x274d => self.fire_arrow_blast(ctx),
            State::Release if self.code == 0x2747 => self.cannon(ctx),
            State::Release if self.code == 0x276f => self.bamboo_shot(ctx),
            State::Knocked if self.code == 0x276f => self.projectile(ctx),
            State::Bound | State::Stay if self.code == 0x276f => self.bamboo_impact(ctx),
            State::Bound | State::Stay | State::DropBound | State::DropStay
                if self.code == 0x2747 =>
            {
                self.explosion(ctx)
            }
            State::Water if self.code == 0x2746 => self.drop_stay(ctx),
            State::Reflected => self.projectile(ctx),
            State::Release | State::Bound | State::Knocked
                if matches!(
                    self.code,
                    0x2713 | 0x2717 | 0x2768 | 0x2769 | 0x276b | 0x2770
                ) =>
            {
                self.projectile(ctx)
            }
            State::Stay if self.code == 0x2713 => self.shuriken_stay(ctx),
            State::Release | State::Drop | State::DropBound | State::Knocked | State::Falling => {
                self.flight(ctx)
            }
            State::StickyFall => self.attach_flight(ctx),
            State::Bound if self.code != 0x2735 => self.flight(ctx),
            State::Stay if matches!(self.code, 0x2715 | 0x2720 | 0x2721 | 0x2723) => {
                self.bomb_stay(ctx)
            }
            State::Stay if matches!(self.code, 0x2718 | 0x2722) => self.ground_item(ctx),
            State::Stay if self.code == 0x2714 => self.caltrop_stay(ctx),
            State::Stay if self.code == 0x2736 => self.mouse(ctx),
            State::Stay if self.code == 0x2745 => self.fireworks(ctx),
            State::Stay if self.code == 0x271f => self.claymore(ctx),
            State::Stay if matches!(self.code, 0x2719 | 0x271c | 0x2737) => self.lure_stay(ctx),
            State::Stay if self.code == 0x274b => self.bone_stay(ctx),
            State::Stay if self.ordinary_move() => {
                self.state = State::DropStay;
                self.drop_stay(ctx)
            }
            State::Stay if self.code != 0x2735 => self.bottle_stay(ctx),
            State::Water
                if !matches!(
                    self.code,
                    0x2735 | 0x2714 | 0x271f | 0x2722 | 0x2738 | 0x2745 | 0x276b..=0x2771
                ) =>
            {
                self.sink(ctx)
            }
            State::Water if self.code == 0x2738 => self.drop_stay(ctx),
            State::DropStay => self.drop_stay(ctx),
            State::Explosion => self.explosion(ctx),
            State::Stationary => self.stationary(ctx),
            State::PickingUp => self.picking_up(ctx),
            State::KickedRice => self.kicked_rice(ctx),
            State::Expiring => self.expiring(ctx),
            State::Snorkel => {
                if self.step == 0 {
                    self.body.flags |= 0x1000;
                    self.body.position = Vec3::Z * 40.;
                    self.step = 9;
                } else if owner.motion != 200 {
                    self.body.flags |= 8;
                }
                self.visible = true;
            }
            State::Dummy => match self.step {
                0 => {
                    self.body.position = owner.position;
                    self.body.velocity = Vec3::ZERO;
                    self.frames = 60;
                    self.body.flags &= !0x200;
                    self.step = 1;
                }
                1 => {
                    self.body.radius = 200.0;
                    self.enter(ctx.combat);
                    ctx.events.push(HitEvent::Effect {
                        actor: self.id,
                        kind: 0x6d,
                        position: self.body.position,
                        angles: Vec3::NEG_Y,
                    });
                    ctx.events.push(self.sound_event(0x3e));
                    self.frames = 90;
                    self.draw = Draw::Dummy;
                    self.step = 2;
                }
                2 if self.frames > 75 => (),
                _ => {
                    self.body.flags |= 0x10000;
                    self.step = 3;
                    self.dummy_move(stage);
                }
            },
            State::Bound => {
                // The dummy's horizontal direction and speed were cleared at initialization.
                if self.step == 0 {
                    self.step = 1;
                }
                self.dummy_move(stage);
            }
            State::Stay => {
                self.step = 3;
                self.visible = true;
            }
            State::Water => {
                self.body.flags |= 8;
                self.step = 1;
            }
            State::Caltrops
            | State::Spread
            | State::Initialize
            | State::MapInit
            | State::Kill
            | State::WeaponDrop(_) => {
                unreachable!()
            }
        }
        // ArrowDisp uses the local offset on impact. ArrowStay follows the host next tick.
        if self.visible
            && self.body.flags & 0x1800 == 0x1800
            && self.hit_target.is_some()
            && self.state != State::Top
            && (self.code != 0x2765 || self.step != 0)
        {
            self.update_attachment(ctx);
        }
        if self.state != State::Top {
            self.request_loop(ctx);
        }
        match self.draw {
            Draw::None => (),
            Draw::Dummy => self.dummy_delete(ctx.combat, ctx.phase),
            Draw::Fuse => self.fuse(ctx),
            Draw::Smoke => self.smoke(ctx),
            Draw::Rolling => self.angles.x = crate::math::wrap(self.angles.x + 0.34906584),
            Draw::Bone => (),
            Draw::Remote => self.remote_switch(ctx),
            Draw::Firecracker => ctx.events.push(HitEvent::LoopSound {
                item: self.id,
                position: self.body.position,
                channel: 1,
            }),
        }
        if self.body.flags & 0xc0 != 0
            && let Some(o) = ctx.combat.object_mut(Some(self.id))
        {
            if let Hit::Cylinder { center, .. } | Hit::Sphere { center, .. } = &mut o.body {
                *center = self.body.position;
            }
            o.position = self.body.position;
            o.velocity = self.body.velocity;
            o.radius = self.body.radius;
            o.owner = self.owner;
            o.item_flags = self.body.flags;
            o.effect_position = self.effect_position;
        }
        Ok(())
    }

    fn dummy_delete(&mut self, combat: &mut Combat, phase: &mut u8) {
        if self.body.flags & 0x4000 != 0 {
            self.alpha -= 0.8;
            if self.alpha <= 10.0 {
                self.remove(combat);
                self.body.flags |= 8;
                self.draw = Draw::None;
                return;
            }
        }
        let old = self.frames;
        self.frames = self.frames.wrapping_sub(1);
        if old <= 0 {
            self.remove(combat);
            return;
        }
        *phase = phase.wrapping_add(1);
        if let Some(o) = combat.object_mut(Some(self.id)) {
            o.position = self.body.position;
            o.item_flags = self.body.flags;
            o.strike.hits[0] = if *phase & 3 == 0 {
                Hit::Cylinder {
                    center: self.body.position,
                    offset: Vec3::ZERO,
                    radius: 200.0,
                    height: -200.0,
                }
            } else {
                Hit::None
            };
        }
    }
}

pub(crate) enum ItemPass {
    Running(Option<crate::player::View>),
    Paused,
}

impl Mission {
    /// Runs after characters and weapons at task priority 10000.
    pub fn tick_items(
        &mut self,
        stage: &Stage,
        data: &crate::player::Resources,
        player: &mut Player,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.tick_items_with_roster(stage, data, player, None, timer)
            .expect("No companion animation to resolve without a roster");
    }

    pub fn tick_items_with_roster(
        &mut self,
        stage: &Stage,
        data: &crate::player::Resources,
        player: &mut Player,
        roster: Option<&mut crate::enemy::Roster>,
        timer: &mut impl FnMut() -> u16,
    ) -> tenchu_assets::Result<()> {
        self.tick_swarms(timer);
        self.run_items(
            stage,
            data,
            (player, None),
            roster,
            ItemPass::Running(None),
            timer,
        )?;
        self.total_count = self.total_count.wrapping_add(1);
        Ok(())
    }

    pub(crate) fn tick_swarms(&mut self, timer: &mut impl FnMut() -> u16) {
        let first_event = self.hit_events.len();
        let manager = &mut self.items;
        manager.tick_swarms(
            &mut self.combat,
            &mut self.hit_events,
            &mut self.random,
            timer,
        );
        self.enemy_signals(first_event);
    }

    pub(crate) fn run_items(
        &mut self,
        stage: &Stage,
        data: &crate::player::Resources,
        (player, mut partner): (&mut Player, Option<&mut crate::coop::Partner>),
        mut roster: Option<&mut crate::enemy::Roster>,
        pass: ItemPass,
        timer: &mut impl FnMut() -> u16,
    ) -> tenchu_assets::Result<()> {
        let first_event = self.hit_events.len();
        let manager = &mut self.items;
        let scene_camera = match pass {
            ItemPass::Running(view) => {
                for delay in &mut manager.sound_delay {
                    if *delay > 0 {
                        *delay -= 1;
                    }
                }
                if manager.fireworks_frames > 0 {
                    manager.fireworks_frames -= 1;
                }
                if self.pending_precaution != 4 {
                    manager.whistle &= 0x7fff;
                }
                manager.phase = manager.phase.wrapping_add(1);
                manager.hit_phase = manager.phase;
                view
            }
            ItemPass::Paused => None,
        };
        // ItemManagerPause walks the same list. Placement, weapon drops,
        // projectile managers and NinguInit have identical callbacks in
        // both passes. A regular NinguPause only redraws the last pose.
        manager.place(data, &self.selection, &mut self.random, timer);
        let primary = HeroTarget::new(player, true);
        let second = partner
            .as_deref()
            .map(|p| HeroTarget::new(&p.player, p.visible));
        // CutReadSeTask switches NowCamera to camera 7 for the shared
        // scene. The object visibility block follows glbPlayer->position.
        let scene_viewer = scene_camera.map(|_| player.actor.position);
        let mut break_probe_used = false;
        let mut i = 0;
        while i < manager.items.len() {
            let state = manager.items[i].state;
            if matches!(pass, ItemPass::Paused)
                && !matches!(
                    state,
                    State::MapInit
                        | State::Initialize
                        | State::WeaponDrop(_)
                        | State::Spread
                        | State::Caltrops
                )
            {
                i += 1;
                continue;
            }
            if let State::WeaponDrop(source) = state {
                let actor = if source == player.actor.id {
                    Some(&mut *player)
                } else {
                    roster
                        .as_deref_mut()
                        .and_then(|r| r.by_id_mut(source))
                        .map(|e| &mut e.unit)
                };
                if manager.weapon_tick(i, actor, &mut self.combat)? {
                    manager.free.push(manager.items.remove(i).free_slot());
                } else {
                    i += 1;
                }
                continue;
            }
            let bs04_alive = manager.items[i].code == 0x276c
                && manager.items[i].step == 0
                && roster
                    .as_deref()
                    .is_some_and(crate::enemy::Roster::bs04_alive);
            let id = manager.items[i].owner;
            let (owner, selection, eye, camera_target, data) = if let Some(p) = partner
                .as_deref_mut()
                .filter(|p| id == Some(p.player.actor.id))
            {
                (
                    &mut p.player,
                    &mut p.selection,
                    p.eye,
                    p.camera_target,
                    &p.data,
                )
            } else {
                let owner = id
                    .and_then(|id| roster.as_deref_mut()?.by_id_mut(id))
                    .map_or(&mut *player, |e| &mut e.unit);
                (
                    owner,
                    &mut self.selection,
                    manager.eye,
                    manager.camera_target,
                    data,
                )
            };
            if matches!(state, State::Spread | State::Caltrops) {
                let done = if state == State::Spread {
                    manager.spread_tick(i, owner, &data.items, &mut self.random, timer)
                } else {
                    manager.caltrop_tick(
                        i,
                        owner,
                        &data.items,
                        &mut self.combat,
                        &mut self.random,
                        timer,
                    )
                };
                if done {
                    manager.free.push(manager.items.remove(i).free_slot());
                } else {
                    i += 1;
                }
                continue;
            }
            let item = &mut manager.items[i];
            item.visible = false;
            item.distance.begin();
            item.culled_attachment = false;
            item.moving_shadow = false;
            if item.state == State::MapInit {
                if !manager.model_loading {
                    item.enter(&mut self.combat);
                    item.body.flags |= 4;
                    item.pickup_body(&mut self.combat, true);
                    item.alpha = 128.;
                    item.state = State::Stationary;
                    item.step = 1;
                }
            } else if item.state == State::Initialize {
                if !manager.model_loading {
                    // NinguInit clears MakibisiMasterRun's angle before the child can launch.
                    if item.mode != 5 {
                        item.drop_facing = 0.;
                    }
                    item.state = match item.code {
                        _ if item.mode == 5 => item.initialize_drop(owner, &data.items)?,
                        spear::CODE => State::Spear(Default::default()),
                        0x2735 => State::Dummy,
                        0x2779 => State::Snorkel,
                        _ if item.mode == 3 => {
                            item.body.position = eye;
                            State::Release
                        }
                        _ if matches!(item.mode, 11 | 15) => State::Release,
                        _ => State::Held,
                    };
                    item.alpha = 128.0;
                    item.body.flags = u32::from(item.code == spear::CODE);
                    if item.code == 0x2769 {
                        manager.mask_active = true;
                    }
                    if item.code == 0x2765 {
                        manager.arrow_count += 1;
                        if manager.arrow_count > 12 {
                            manager.clear_arrow = true;
                        }
                    } else if item.code == 0x272f {
                        let id = item.id;
                        let _ = manager.allocate(Some(id), 0x272e);
                    } else if item.code == 0x2718 {
                        manager.colored_rice = (manager.colored_rice + 1) % 100;
                        let colors = [
                            [44, 44, 44],
                            [46, 27, 29],
                            [6, 23, 33],
                            [29, 37, 17],
                            [48, 46, 27],
                        ];
                        item.rice_color = Some(colors[manager.colored_rice as usize % 5]);
                    }
                }
            } else if item.state == State::Kill {
                manager.free.push(item.free_slot());
                manager.items.remove(i);
                continue;
            } else if item.body.flags & 0x18 != 0
                || manager.delete_timer > 0
                || manager.delete_all
                || item.body.position.y >= 200.0
                || item.body.position.y.is_nan()
            {
                item.state = State::Kill;
                item.body.flags |= 0x200008;
                if item.code == 0x2765 {
                    manager.arrow_count = manager.arrow_count.saturating_sub(1);
                }
                if item.code == 0x2769 {
                    manager.mask_active = false;
                }
                if item.code == 0x271c {
                    manager.hive_active = false;
                }
                if item.code == 0x2736 {
                    item.body.flags |= 0x10000;
                }
                if item.code == 0x2714 && item.body.flags & 0x40 == 0 {
                    manager.unlink_child(i, &mut self.combat);
                } else if item.code == 0x2719 {
                    item.remove_rice(&mut self.combat, &mut manager.rice);
                } else {
                    item.remove(&mut self.combat);
                }
            } else if item.code == 0x272e {
                manager.fan_tick(i, &mut self.random, timer);
            } else {
                let add_bolt =
                    item.code == 0x276d && item.state == State::Release && item.step == 2;
                let (eye, camera_target) =
                    scene_camera.map_or((eye, camera_target), |v| (v.eye, v.target));
                let mut ctx = Update {
                    primary: &primary,
                    partner: second.as_ref(),
                    scene_viewer,
                    bs04_alive,
                    incense_change: None,
                    model_loading: manager.model_loading,
                    swarms: &mut manager.swarms,
                    hive_active: &mut manager.hive_active,
                    stage,
                    total_count: self.total_count,
                    eye,
                    camera_target,
                    clear_arrow: &mut manager.clear_arrow,
                    cutscene: self.game.cutscene_status & 1 != 0,
                    fireworks_frames: &mut manager.fireworks_frames,
                    fireworks_source: &mut manager.fireworks_source,
                    owner,
                    selection,
                    rice: &mut manager.rice,
                    phase: &mut manager.hit_phase,
                    break_probe_used: &mut break_probe_used,
                    sound_delay: &mut manager.sound_delay,
                    quake: &mut self.quake,
                    particles: &mut self.particles,
                    combat: &mut self.combat,
                    events: &mut self.hit_events,
                    random: &mut self.random,
                    timer,
                };
                item.update(&mut ctx)?;
                let change = ctx.incense_change;
                if item.draw == Draw::Bone {
                    if item.frames > 0 {
                        item.frames -= 1;
                    } else if self.enemy_control & 4 == 0
                        && let Some(actor) = self.enemies.semimaru
                    {
                        let position = item.body.position;
                        if let Some(roster) = roster.as_deref_mut() {
                            roster.call_semimaru(data, &mut self.combat, position, item.angles)?;
                        }
                        self.enemy_control |= 4;
                        self.semimaru_frames = 2400;
                        self.hit_events.push(HitEvent::Summon {
                            actor,
                            position,
                            angles: item.angles,
                        });
                        self.hit_events.push(HitEvent::Effect {
                            actor,
                            kind: 0x6e,
                            position,
                            angles: Vec3::NEG_Y,
                        });
                        self.hit_events.push(HitEvent::Sound(actor, 0x3e, position));
                        item.body.flags |= 8;
                    }
                }
                if let Some(enter) = change {
                    let id = item.id;
                    manager.update_incense(id, enter);
                }
                if add_bolt {
                    manager.add_bolt(i);
                }
            }
            i += 1;
        }
        if matches!(pass, ItemPass::Paused) {
            return Ok(());
        }
        if manager.delete_timer > 0 {
            manager.delete_timer -= 1;
        }
        self.enemy_signals(first_event);
        self.finish_stow(player);
        if let Some(p) = partner.filter(|p| p.visible) {
            self.finish_stow(&p.player);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{CAPACITY, Manager, State};
    use crate::coop::PARTNER;

    #[test]
    fn eviction_order_at_124_tasks() {
        for (owner, incoming, nested, state, first) in [
            (0, 0, false, State::Held, 0),
            (0, 0x100, false, State::Held, 0),
            (0, PARTNER, true, State::Held, 2),
            (PARTNER, 0, false, State::Held, 2),
            (PARTNER, 0, false, State::Falling, 0),
        ] {
            let mut tasks = Manager::default();
            let aim = tasks.allocate(Some(owner), 0x2713).unwrap();
            tasks.item_mut(aim).unwrap().state = state;
            let master = tasks.allocate(Some(incoming), 0x2714).unwrap();
            tasks.item_mut(master).unwrap().body.flags = 3;
            for _ in 2..CAPACITY - 5 {
                tasks.allocate(Some(incoming), 0x2714).unwrap();
            }
            let parent = tasks.allocate(Some(incoming), 0x272f).unwrap();
            assert!(tasks.items.iter().all(|i| i.body.flags & 8 == 0));
            if nested {
                tasks.allocate(Some(parent), 0x272e).unwrap();
            } else {
                tasks.allocate(Some(incoming), 0x2714).unwrap();
            }
            let mut marked = tasks
                .items
                .iter()
                .enumerate()
                .filter_map(|(n, i)| (i.body.flags & 8 != 0).then_some(n));
            assert_eq!(marked.next(), Some(first));
            assert_eq!(marked.next(), None);
        }
    }
}
