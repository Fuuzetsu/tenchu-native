use super::*;
use crate::math::wrap;

const FLOOR: u32 = 216;
const WALL: u32 = 200;
const FLAGS: u32 = 228;
impl<S: ReadAt> Props<'_, '_, S> {
    pub(super) fn free(&self, w: &World) -> Result<Option<(u32, Slot)>> {
        for i in 0..COUNT {
            let at = w.pieces + 8 * i;
            let slot = self.ram.read::<Slot>(at)?;
            if slot.flags & ACTIVE == 0 {
                return Ok(Some((at, slot)));
            }
        }
        Ok(None)
    }
    pub(super) fn base_motion(&mut self, model: u32) -> Result<()> {
        self.host
            .request(self.ram, op::BaseMotion, [model, self.s.motion, 0, 0])?;
        Ok(())
    }
    pub(super) fn allocate(&mut self, w: &World) -> Result<Command> {
        for i in 0..COUNT {
            let at = w.pieces + 8 * i;
            let mut slot = self.ram.read::<Slot>(at)?;
            let t = self.host.tasks.schedule(
                self.ram,
                &mut self.host.pool,
                Spec {
                    priority: 356,
                    size: 644,
                    label: *b"b_bm",
                    group: 16,
                    callback: if w.stage == 1 { w.split } else { w.fragment },
                    alternate: w.show,
                },
            )?;
            slot.task = t;
            if t != 0 {
                self.phase(t + 220, 2)?;
                let prop = usize::from(slot.prop);
                let file = match w.stage {
                    1 => {
                        self.host.files.regions.breakables.splinters
                            [(prop % 6) * 3 + usize::from(slot.mode % 3)]
                    }
                    0 | 16 | 28 => self.material(w)?.shards[prop % 5].files[i as usize % 10],
                    4 => self.material(w)?.shards[1].files[i as usize % 8],
                    29 | 30 => self.material(w)?.shards[prop % 3].files[i as usize % 10],
                    _ => 0,
                };
                if file != 0 {
                    self.load(t + PIECE, file)?;
                }
                self.base_motion(t + PIECE)?;
                self.ram.write(t + SLOT, bytes_of(&i))?;
                slot.flags = 0;
            }
            self.ram.write(at, bytes_of(&slot))?;
        }
        Ok(Done)
    }
    fn replace_piece(&mut self, w: &World, slot: &Slot, index: u32) -> Result<()> {
        let t = slot.task;
        let model = t + PIECE;
        let set = &self.material(w)?.shards[usize::from(slot.prop)];
        let i = usize::from(slot.piece);
        let data = w.data + set.offsets[i];
        let path = self.file(set.files[i])?;
        self.ram.write(model + 36, bytes_of(&data))?;
        let legacy = self.ram.read::<u32>(model + 384)?;
        self.host
            .request(self.ram, op::CloseLegacy, [legacy, 0, 0, 0])?;
        self.host
            .request(self.ram, op::OpenLegacy, [legacy, self.s.device, path, 1])?;
        self.phase(t + STATE, 0)?;
        self.ram.write(t + FRAMES, bytes_of(&((index & 15) + 1)))?;
        self.ram.write(w.pieces + 8 * index, &[slot.flags & !START])
    }
    fn find_wall(&mut self, t: u32, pos: Vec4, frames: i32) -> Result<()> {
        self.ram.write(t + FLAGS, &[0; 4])?;
        let launch = self.vec(t + LAUNCH)?;
        if launch.x.abs() + launch.z.abs() <= 1. {
            return Ok(());
        }
        let delta = Vec3::new(launch.x, 0., launch.z) * frames as f32;
        if let Some((hit, face)) = self.host.collision.shard_wall(pos.truncate(), delta) {
            let index = self.ram.read::<u32>(self.s.motion + 24)?;
            self.ram.write(index, bytes_of(&face))?;
            self.ram.write(t + WALL, bytes_of(&hit))?;
            self.ram.write(t + FLAGS, bytes_of(&1u32))?;
        }
        Ok(())
    }
    fn launch(&mut self, t: u32) -> Result<()> {
        self.base_motion(t + PIECE)?;
        let frames = self.host.rng.below(90) + 180;
        self.ram.write(t + FRAMES, bytes_of(&frames))?;
        let spin = [
            (self.host.rng.unit() - 0.5) * 0.01,
            (self.host.rng.unit() - 0.5) * 0.1,
        ];
        self.ram.write(t + SPIN, bytes_of(&spin))?;
        self.ram.write(t + 64, bytes_of(&30f32))?;
        self.ram.write(t + PIECE + ALPHA, bytes_of(&128f32))?;
        let mut pos = self.vec(t + 32)?;
        self.find_wall(t, pos, frames)?;
        let floor = self.host.terrain.height(pos.truncate(), false).0;
        self.ram.write(t + FLOOR, bytes_of(&floor))?;
        pos.y -= 50.;
        self.put(t + 32, pos.with_w(1.))?;
        self.phase(t + STATE, 1)
    }
    fn bounce(&mut self, t: u32, frames: i32) -> Result<()> {
        let mut pos = self.vec(t + 32)?;
        let floor = self.ram.read::<f32>(t + FLOOR)?;
        let mut velocity = self.vec(t + VELOCITY)?;
        if pos.y > floor {
            pos.y = floor;
            let launch = self.vec(t + LAUNCH)?;
            velocity = (launch * 0.3).with_w(launch.w);
            self.put(t + LAUNCH, velocity)?;
            let [x, y] = self.ram.read::<[f32; 2]>(t + SPIN)?;
            let spin = [
                (self.host.rng.unit() - 0.5) * x,
                (self.host.rng.unit() - 0.5) * 0.1 * y,
            ];
            self.ram.write(t + SPIN, bytes_of(&spin))?;
        }
        if self.ram.read::<u32>(t + FLAGS)? & 1 != 0 {
            let [nx, nz, x, z] = self.ram.read::<[f32; 4]>(t + WALL)?;
            if (pos.x - x).abs() <= 30. && (pos.z - z).abs() <= 30. {
                // The signed normal components select the axis, even on a diagonal.
                if nx > nz {
                    if nx * velocity.x < 0. {
                        velocity.x = -velocity.x;
                    }
                } else if nz * velocity.z < 0. {
                    velocity.z = -velocity.z;
                }
                self.find_wall(t, pos, frames)?;
            }
        }
        self.put(t + 32, (pos + velocity).with_w(velocity.w))?;
        velocity.y += 0.3;
        self.put(t + VELOCITY, velocity)
    }
    pub(super) fn shard(&mut self, w: &World, t: u32, kind: u32) -> Result<Command> {
        if kind != SHOW_PIECE && self.s.end != 0 {
            self.ram.write(t, bytes_of(&[w.remove, 0]))?;
            return Ok(Done);
        }
        let index = self.ram.read::<u32>(t + SLOT)?;
        let at = w.pieces + 8 * index;
        let slot = self.ram.read::<Slot>(at)?;
        let model = t + PIECE;
        if slot.flags & ACTIVE == 0 {
            return Ok(Done);
        }
        if kind == SHOW_PIECE {
            self.submit(model, 0, false)?;
            return Ok(Done);
        }
        if kind == BAMBOO_PIECE {
            return self.splinter(w, slot, at);
        }
        if slot.flags & START != 0 {
            self.replace_piece(w, &slot, index)?;
        }
        let frames = self.ram.read::<i32>(t + FRAMES)?;
        if self.ram.read::<u16>(t + STATE)? == 0 {
            self.ram.write(t + FRAMES, bytes_of(&(frames - 1)))?;
            if frames <= 0 {
                self.launch(t)?;
            }
            return Ok(Done);
        }
        self.bounce(t, frames)?;
        self.host
            .request(self.ram, op::ModelBounds, [model, self.s.bounds, 0, 0])?;
        self.ram.write(t + FRAMES, bytes_of(&(frames - 1)))?;
        if frames == 0 {
            self.ram.write(at, &[slot.flags & !ACTIVE])?;
            return Ok(Done);
        }
        self.put(model + POSITION, self.vec(t + 32)?)?;
        let [x, y] = self.ram.read::<[f32; 2]>(t + SPIN)?;
        let mut a = self.vec(model + 128)?;
        a.x = wrap(a.x + x);
        a.y = wrap(a.y + y);
        self.put(model + 128, a)?;
        self.host
            .request(self.ram, op::AdvanceModel, [model, self.s.motion, 0, 0])?;
        let opacity = self.ram.read::<f32>(model + ALPHA)?;
        if frames - 1 <= 60 && opacity >= 2.13 {
            self.ram.write(model + ALPHA, bytes_of(&(opacity - 2.13)))?;
        }
        let key = self
            .host
            .request(self.ram, op::DrawModel, [self.s.world, model, 0x7000, 0])?;
        if key != u32::MAX && frames > 60 {
            let mut point = self.vec(t + 32)?.truncate();
            point.y = self.ram.read::<f32>(t + FLOOR)? - 3.;
            let frame = self.host.cues.effects(self.ram, self.host.layout.flags)?;
            let mut view = frame.view(self.ram, 0)?;
            view.shard_shadow(point);
            frame.append(self.ram, &view)?;
        }
        Ok(Done)
    }
}
