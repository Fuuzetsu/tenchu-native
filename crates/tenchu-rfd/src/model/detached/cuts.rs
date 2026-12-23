//! Optional combat cuts use the same joint flight, floor test and bounce
//! as the scripted neck cut. A wrist travels with its forearm.
use super::*;
use crate::math;
use bytemuck::{Pod, Zeroable};
use tenchu_core::game::dismemberment::{HeadRest, Settings};

pub(super) const HEAD: u8 = 11;
const RIGHT: u8 = 14;
const LEFT: u8 = 18;
const RENDER: u32 = 212;
const ACTIVE: u32 = 0x800;
const QUARTER: f32 = std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Cut {
    pub(crate) root: u8,
    rest: u8,
    _padding: [u8; 2],
}

impl Cut {
    pub(crate) fn read(ram: &Memory<'_>, model: u32) -> Result<Self> {
        ram.read(model + 64)
    }
    pub(crate) fn stump(self) -> (u32, u32) {
        match self.root {
            RIGHT => (13, 14),
            LEFT => (17, 18),
            _ => (10, 11),
        }
    }
    pub(in crate::model) fn arm(self) -> bool {
        matches!(self.root, RIGHT | LEFT)
    }
    fn choose(s: Settings, player: bool, dive: bool, rng: &mut Random, seed: u32) -> Option<Self> {
        let (head, arm, side) = if player {
            if !s.player {
                return None;
            }
            (s.player_head, s.player_arms, s.player_right_arm)
        } else {
            if !s.enabled {
                return None;
            }
            (if dive { s.dive_head } else { 0 }, s.arms, s.right_arm)
        };
        let mut roll = |chance: u16| chance != 0 && rng.below(100) < i32::from(chance);
        let root = if roll(head) {
            HEAD
        } else if roll(arm) {
            if roll(side) { RIGHT } else { LEFT }
        } else {
            return None;
        };
        let rest = match s.head_rest {
            HeadRest::Tumble => 0,
            HeadRest::FaceUp => 1,
            HeadRest::Left => 2,
            HeadRest::Right => 3,
            HeadRest::Varied => 1 + (seed % 3) as u8,
        };
        Some(Self {
            root,
            rest,
            ..Default::default()
        })
    }
    pub(super) fn resting(self, mesh: &Skeleton<'_>, part: &Pose) -> Option<Matrix> {
        if self.arm() {
            return Some(frozen(mesh, part));
        }
        if self.root != HEAD || self.rest == 0 || part.flags & STOPPED == 0 {
            return None;
        }
        let orientation = match self.rest {
            1 => math::rotation_x(QUARTER),
            2 => math::rotation_z(QUARTER),
            _ => math::rotation_z(-QUARTER),
        };
        let rest = multiply(orientation, math::rotation_y(part.scratch[0][0]));
        Some(multiply(super::super::flip_y(rest), mesh.inverse))
    }
    pub(in crate::model) fn restore(self, ram: &mut Memory<'_>, model: u32) -> Result<bool> {
        if self.root == 0 || ram.read::<f32>(model - 160 + 72)? <= 0. {
            return Ok(false);
        }
        // Easy continues and resurrection can reuse the old model.
        let render = ram.read::<u32>(model + RENDER)?;
        ram.write(model + RENDER, bytes_of(&(render & !ACTIVE)))?;
        ram.write(model + 64, &[0; 4])?;
        Ok(true)
    }
}

pub(crate) fn combat(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    s: Settings,
    [model, source, context, _]: [u32; 4],
) -> Result<()> {
    if !s.enabled && !s.player || source == 0 || model < 160 {
        return Ok(());
    }
    let actor = model - 160;
    let [action, change] = ram.read::<[u32; 2]>(context)?;
    if action != 23
        || change & 4 != 0
        || ram.read::<f32>(actor + 72)? > 0.
        || ram.read::<u32>(model + RENDER)? & ACTIVE != 0
        || ram.read::<u16>(model + 362)? < 20
        || ram.read::<u32>(model + 40)? == 0
    {
        return Ok(());
    }
    let id = ram.read::<u16>(model + 216)?;
    if !crate::blood::impacts::allows_cut(id) || id == 35 {
        return Ok(());
    }
    let player = crate::arena::is_player(ram.read::<u8>(actor + 915)?);
    if !player && !matches!(ram.read::<i16>(actor + 132)?, 1000..=2999) {
        return Ok(());
    }
    let attacker = crate::actors::player::hit::credit::owner(ram, source)?;
    if attacker == 0
        || attacker == actor
        || !matches!(ram.read::<i16>(attacker+132)?,1..=4|1000..=2999)
    {
        return Ok(());
    }
    let dive = ram.read::<u32>(attacker + 808)? == 54;
    let Some(cut) = Cut::choose(s, player, dive, rng, actor / 4) else {
        return Ok(());
    };
    ram.write(model + 64, bytes_of(&cut))?;
    if !cut.arm() {
        start(ram, model, 0, rng)?;
        let address = pose(ram, model, 11)?;
        let mut part: Pose = ram.read(address)?;
        part.scratch[0][0] = ram.read(model + 132)?;
        ram.write(address, bytes_of(&part))?;
        return Ok(());
    }
    let at = pose(ram, model, u32::from(cut.root))?;
    let mut part: Pose = ram.read(at)?;
    let mut wrist: Pose = ram.read(at + size_of::<Pose>() as u32)?;
    let shoulder: Pose = ram.read(at - size_of::<Pose>() as u32)?;
    hold(&mut part);
    hold(&mut wrist);
    // Keep the other end at the elbow while the shoulder animates.
    wrist.scratch[0] = transform(
        &inverse(&shoulder.world).unwrap_or(math::IDENTITY),
        part.world[3],
    );
    ram.write(at + size_of::<Pose>() as u32, bytes_of(&wrist))?;
    part.release(ram.read(model + 132)?, false, rng);
    for i in 0..3 {
        part.scratch[0][i] = wrist.world[3][i] - part.position[i];
    }
    ram.write(at, bytes_of(&part))?;
    let render = ram.read::<u32>(model + RENDER)? | ACTIVE;
    ram.write(model + RENDER, bytes_of(&render))?;
    let flags = ram.read::<u32>(model + 76)? | 0x80;
    ram.write(model + 76, bytes_of(&flags))?;
    Ok(())
}

pub(super) fn wrist(
    ram: &mut Memory<'_>,
    mesh: &Skeleton<'_>,
    at: u32,
    part: &Pose,
    index: u32,
) -> Result<()> {
    let address = at + size_of::<Pose>() as u32;
    let mut hand: Pose = ram.read(address)?;
    for i in 0..3 {
        hand.position[i] = part.position[i] + part.scratch[0][i];
    }
    hand.position[3] = 1.;
    let orientation = frozen(mesh, &hand);
    mesh.place(ram, &mut hand, index + 1, Some(orientation))?;
    ram.write(address, bytes_of(&hand))
}

fn hold(pose: &mut Pose) {
    let world = glam::Mat4::from_cols_array_2d(&pose.world);
    let turn = glam::Quat::from_mat4(&world);
    pose.scratch[1] = if turn.is_finite() && turn.length_squared() > 0. {
        turn.normalize().to_array()
    } else {
        glam::Quat::IDENTITY.to_array()
    };
}
fn frozen(mesh: &Skeleton<'_>, pose: &Pose) -> Matrix {
    let turn = glam::Quat::from_array(pose.scratch[1]);
    let world = glam::Mat4::from_quat(turn).to_cols_array_2d();
    multiply(super::super::flip_y(world), mesh.inverse)
}

pub(crate) fn elbow(ram: &Memory<'_>, model: u32, joint: u32) -> Result<Vec3> {
    let anchor: Pose = ram.read(pose(ram, model, joint - 1)?)?;
    let wrist: Pose = ram.read(pose(ram, model, joint + 1)?)?;
    Ok(Vec3::from_slice(&transform(
        &anchor.world,
        wrist.scratch[0],
    )))
}
