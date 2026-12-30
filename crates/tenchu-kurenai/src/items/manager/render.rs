//! NinguModelDispRequest, plus the items which request a legacy matrix directly.
use super::{Item, State, spear};
use crate::{
    Stage,
    motion::{Model, orientation, product},
    world::World,
};
use glam::{Mat4, Vec3};
use tenchu_assets::kurenai::{items::BASE, scenery::Light};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemModel {
    pub id: usize,
    pub slot: u16,
    pub index: u16,
    pub matrix: Mat4,
    pub mounted: bool,
    pub extra_light: Option<Light>,
    /// Multipliers relative to mcoldef (128,128,128,128).
    pub color: [f32; 4],
}

/// The height rejection leaves flag 0x8000 untouched.
pub(super) fn display_check(
    stage: &Stage,
    cutscene: bool,
    eye: Vec3,
    viewer: Vec3,
    position: Vec3,
) -> Option<bool> {
    let (range, height) = if cutscene {
        (1000000., 700.)
    } else {
        (6250000., 1500.)
    };
    let d = eye - position;
    (d.y.abs() <= height).then(|| {
        stage.object_visible(viewer.into(), position.into()) && d.x * d.x + d.z * d.z < range
    })
}

impl Item {
    // A host relocation interrupts hand callbacks between ticks. Suppress
    // their previous draw requests until the normal task retires them.
    pub(super) fn interrupted_attachment(&self) -> bool {
        self.user_action == -1 && self.attached()
    }

    pub(crate) fn projects_shadow(&self, world: &World, eye: Vec3, viewer: Vec3) -> bool {
        self.moving_shadow
            && self.body.flags & 0x8800 == 0
            && (eye - self.body.position).length_squared() >= 1500.
            && display_check(
                &world.stage,
                world.mission.game.cutscene_status & 1 != 0,
                eye,
                viewer,
                self.body.position,
            ) == Some(true)
    }

    fn dart_in_flight(&self) -> bool {
        matches!(self.code, 0x2717 | 0x276b | 0x2770 | 0x2780)
            && matches!(
                self.state,
                State::Release
                    | State::Reflected
                    | State::Knocked
                    | State::Bound
                    | State::Stay
                    | State::Water
                    | State::Falling
            )
    }

    fn pause_request(&self) -> bool {
        match self.state {
            State::Initialize
            | State::MapInit
            | State::Kill
            | State::Spread
            | State::Caltrops
            | State::WeaponDrop(_) => false,
            // KaginawaPause only calls ropeDraw.
            State::HookFlight | State::HookWait | State::HookPull => false,
            // NinguPause tests the hide flag. A successful NinguDispCheck
            // clears it per view, even for rounds initially hidden in hand.
            _ => {
                self.body.flags & 0x8000 == 0
                    || self.culled_attachment
                    || self.visible && !self.direct_request()
                    || self.dart_in_flight()
            }
        }
    }

    fn direct_request(&self) -> bool {
        match self.code {
            0x271f => self.state == State::Stay && self.step >= 4,
            0x272e => true,
            0x274d | 0x2765 => {
                !matches!(
                    self.state,
                    State::Held | State::Stationary | State::PickingUp
                ) && self.hit_target.is_none()
            }
            _ => self.dart_in_flight(),
        }
    }

    pub(super) fn mount(&self) -> Option<(usize, Vec3)> {
        Some(match self.state {
            State::Held | State::Snorkel if self.body.flags & 0x1000 != 0 => {
                (self.owner?, self.body.position)
            }
            State::Top => return None,
            _ if self.body.flags & 0x1800 == 0x1800 => (self.hit_target?, self.local_position),
            _ => return None,
        })
    }

    pub(super) fn mounted(&self, combat: &super::Combat) -> Option<(Mat4, Vec3)> {
        let (id, local) = self.mount()?;
        let pose = combat.poses.get(&id)?;
        let bone = *pose.bones.get(self.attached_bone)?;
        let parent = Model::mount_axes(bone, self.attached_bone);
        Some((
            product(parent, orientation(self.angles, local)),
            pose.translation,
        ))
    }

    fn matrix(&self, world: &World) -> (Mat4, Vec3, bool) {
        if let State::Spear(shaft) = self.state {
            return (
                orientation(self.angles, shaft.translation),
                shaft.translation,
                false,
            );
        }
        if let Some((matrix, position)) = self.mounted(&world.mission.combat) {
            return (matrix, position, true);
        }
        let mut p = self.body.position;
        let mut angles = self.angles;
        if self.code == 0x272e
            && let Some(parent) = self.owner.and_then(|id| world.mission.items.item(id))
        {
            // The spinning fan follows the bomb's absolute position. Its
            // orientation still uses the bomb's local X and Y angles.
            if let Some((matrix, _)) = parent.mounted(&world.mission.combat) {
                p = matrix.w_axis.truncate();
            }
            let base = orientation(parent.angles, p);
            return (
                product(base, crate::math::rotation::y(self.angles.y)),
                p,
                false,
            );
        }
        if self.code == 0x2713
            && (self.spin != 0. || self.angles.z != 0.)
            && self.body.flags & 0x200000 == 0
        {
            let mut m = crate::math::rotation::y(self.spin);
            m = product(crate::math::rotation::x(angles.x), m);
            m = product(crate::math::rotation::z(angles.z), m);
            m = product(crate::math::rotation::y(angles.y), m);
            m.w_axis = p.extend(1.);
            return (m, p, false);
        }
        if self.hive_open() {
            angles = Vec3::ZERO;
        }
        (orientation(angles, p), p, false)
    }

    pub(crate) fn spear_shadow(&self, world: &World, viewer: Vec3) -> Option<[Vec3; 4]> {
        if !matches!(self.state, State::Spear(_)) || !self.visible || !spear::in_view(viewer) {
            return None;
        }
        let trap = world.stage.spear.as_ref()?;
        let (matrix, ..) = self.matrix(world);
        let [a, b] = trap.bounds.map(|p| {
            crate::motion::transform(matrix, Vec3::from(p).extend(1.))
                .truncate()
                .with_y(trap.shadow_y)
        });
        Some([a.with_z(b.z), a, b, b.with_z(a.z)])
    }

    fn model(&self, world: &World, eye: Vec3, viewer: Vec3) -> Option<ItemModel> {
        if self.interrupted_attachment() {
            return None;
        }
        let direct = if world.mission.game.paused {
            if !self.pause_request() {
                return None;
            }
            self.dart_in_flight()
        } else if matches!(self.state, State::Spear(_)) {
            if !self.visible || !spear::in_view(viewer) {
                return None;
            }
            true
        } else {
            if !self.visible && !self.culled_attachment {
                return None;
            }
            self.direct_request()
        };
        let (matrix, position, mounted) = self.matrix(world);
        if !direct
            && display_check(
                &world.stage,
                world.mission.game.cutscene_status & 1 != 0,
                eye,
                viewer,
                position,
            ) != Some(true)
        {
            return None;
        }
        let row = world
            .data
            .items
            .world
            .get(self.code.checked_sub(BASE)? as usize)?;
        let (slot, index) = if self.hive_open() {
            (78, 13)
        } else if self.egg_impact() && self.step >= 3 {
            (78, 65)
        } else {
            row.legacy?
        };
        let [r, g, b] = self.rice_color.unwrap_or([128; 3]).map(f32::from);
        Some(ItemModel {
            id: self.id,
            slot,
            index,
            matrix,
            mounted,
            extra_light: None,
            color: [r, g, b, self.alpha].map(|v| v / 128.),
        })
    }
}

impl World {
    /// The area grid follows the player, whereas the distance tests follow
    /// the camera. Re-evaluate both when drawing a second view.
    pub fn item_models(&self, eye: Vec3, viewer: Vec3) -> impl Iterator<Item = ItemModel> {
        let manager = &self.mission.items;
        let objects = manager
            .items
            .iter()
            .filter_map(move |item| item.model(self, eye, viewer));
        let bees = manager.swarms.iter().flat_map(move |swarm| {
            swarm
                .bees
                .iter()
                .filter(|bee| bee.visible)
                .map(move |bee| ItemModel {
                    id: bee.id,
                    slot: 78,
                    index: 14,
                    matrix: orientation(Vec3::Y * bee.yaw, bee.position),
                    mounted: false,
                    extra_light: self.light_slot(30),
                    color: [1., 1., 1., swarm.alpha / 128.],
                })
        });
        objects.chain(bees)
    }
}
