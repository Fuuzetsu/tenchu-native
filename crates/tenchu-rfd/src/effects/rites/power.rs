use super::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Aura {
    model: u32,
    joint: [Vector; 6],
    previous: [Vector; 6],
    position: [Vector; 24],
    velocity: [Vector; 24],
    tile: [i16; 24],
    size: [f32; 24],
    alpha: [u8; 24],
    remaining: [i16; 24],
    phase: [i16; 24],
    life: i16,
    delay: i16,
    intensity: u8,
    pad: [u8; 3],
}

pub(super) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    kind: u32,
    model: u32,
    duration: u32,
) -> Result<u32> {
    let (label, callbacks) = match kind {
        op::StartTimedAura => (*b"TAur", [op::StepTimedAura, op::DrawTimedAura]),
        op::StartRedSinm => (*b"efRI", [op::StepRedAura, op::DrawRedAura]),
        op::StartGoldSinm => (*b"efCH", [op::StepGoldAura, op::DrawGoldAura]),
        _ => unreachable!(),
    };
    let mut aura = Aura {
        model,
        ..Aura::zeroed()
    };
    for (joint, index) in aura.joint.iter_mut().zip(host.files.ordnance.power_joints) {
        *joint = model::joint_point(ram, model, index)?;
    }
    if kind == op::StartTimedAura {
        aura.life = duration as i16;
        aura.delay = (duration >> 16) as i16;
    } else {
        aura.life = (duration as i16).wrapping_add(70);
        aura.delay = 70;
    }
    schedule(host, ram, label, callbacks, &aura)
}

pub(super) fn renew(ram: &mut Memory<'_>, id: u32, duration: i16) -> Result<()> {
    ram.write(
        id + 32 + std::mem::offset_of!(Aura, life) as u32,
        bytes_of(&[duration.wrapping_add(70), 0]),
    )
}

impl Aura {
    fn advance(&mut self, rng: &mut Random, time: i16) {
        for i in 0..24 {
            let joint = self.joint[i / 4];
            if self.phase[i] == 0 {
                self.position[i] = add(
                    joint,
                    [(rng.unit() - 0.5) * 20., 0., (rng.unit() - 0.5) * 20., 0.],
                );
                self.velocity[i] = [0., -rng.unit() * 0.5 - 0.4, 0., 0.];
                self.tile[i] = rng.below(4) as i16;
                self.size[i] = rng.unit() * 8. + 5.;
                self.alpha[i] = 0;
                self.remaining[i] = rng.below(20) as i16;
                self.phase[i] = 1;
            } else {
                let v = &mut self.velocity[i];
                v[1] -= 0.05;
                v[0] += (rng.unit() - 0.5) * 0.4;
                v[2] += (rng.unit() - 0.5) * 0.4;
                let delta = std::array::from_fn(|axis| joint[axis] - self.previous[i / 4][axis]);
                self.position[i] = add(add(self.position[i], *v), delta);
                if self.remaining[i] % 5 == 0 {
                    self.tile[i] = (self.tile[i] + 1) & 3;
                }
                self.alpha[i] = (self.alpha[i] + 2).min((self.remaining[i] * 2) as u8);
                if self.remaining[i] != 0 {
                    self.remaining[i] -= 1;
                } else if time > 20 {
                    self.phase[i] = 0;
                }
            }
        }
        self.previous = self.joint;
    }

    fn draw(&self, view: &mut View, eye: Vec3, gold: bool) {
        let rgb = if gold { 0xffff00 } else { 0x780f00 };
        let center = self
            .position
            .iter()
            .map(|&[x, y, z, _]| Vec3::new(x, -y, z))
            .sum::<Vec3>()
            / 24.;
        let mut world = view.inverse_camera();
        world[3] = center.extend(1.).to_array();
        let (depth, outside) = view.test_point(world[3]);
        if outside {
            return;
        }
        let start = view.header(depth, tag::QUADS_ADD, Some(6), world);
        let mut count = 0;
        for i in 0..24 {
            if self.phase[i] == 0 || self.remaining[i] == 0 {
                continue;
            }
            let left = f32::from(self.tile[i]) * 32. + 0.5;
            let [x, y, _, _] = self.position[i];
            let alpha = u32::from(self.alpha[i]) * if gold { 1 } else { 2 };
            let vertices = Vertex::square(
                self.size[i],
                [left, 0.5, left + 31., 31.5].map(|v| v / 256.),
            );
            for j in [0, 1, 3, 2] {
                let v = vertices[j];
                let point = Point {
                    position: [v.x + x - center.x, v.y - y - center.y, 0.],
                    color: alpha << 24 | rgb,
                    uv: [v.u, v.v],
                };
                view.words
                    .extend_from_slice(bytemuck::cast_slice(std::slice::from_ref(&point)));
            }
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
        // The glow loop retains the preceding inner loop's index of four.
        // The sixth glow reads the next fields in the original layout.
        let uv = [224.5, 64.5, 255., 95.5].map(|v| v / 256.);
        for i in (4..=24).step_by(4) {
            let [x, y, z, _] = self.position.get(i).copied().unwrap_or(self.velocity[0]);
            let alpha = self
                .alpha
                .get(i)
                .copied()
                .unwrap_or(self.remaining[0] as u8);
            let p = Vec3::new(x, -y, z);
            let d = eye - p;
            let length = (d.length_squared() + 1.).sqrt();
            let c = d * (1. / length) * 30. + p;
            view.billboard(
                Vec3::new(c.x, -c.y, c.z),
                Vertex::square(36., uv),
                u32::from(alpha) << 24 | rgb,
                Material::Add(6),
            );
        }
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<()> {
    let mut aura = ram.read::<Aura>(id + 32)?;
    let external = matches!(service, op::StepTimedAura | op::DrawTimedAura);
    let gold = matches!(service, op::StepGoldAura | op::DrawGoldAura);
    let update = matches!(
        service,
        op::StepGoldAura | op::StepRedAura | op::StepTimedAura
    );
    if update
        && (scene.end
            || (!external && aura.life == 0)
            || ram.read::<u32>(aura.model + 212)? & 0x400 != 0)
    {
        return Tasks::destroy(ram, id);
    }
    let time = if external {
        let timer = u32::from(aura.life as u16) | (u32::from(aura.delay as u16) << 16);
        let time = ram.read::<i16>(timer)?;
        if time <= 0 {
            return Ok(());
        }
        time
    } else {
        aura.life
    };
    if update {
        for (joint, index) in aura.joint.iter_mut().zip(host.files.ordnance.power_joints) {
            *joint = model::joint_point(ram, aura.model, index)?;
            joint[1] -= 5.;
        }
        aura.advance(&mut host.rng, time);
        aura.intensity = if external {
            ((time >> 2) as u8).min(5)
        } else {
            ((time >> 1) as u8).min(10)
        };
        if !external {
            if !gold {
                aura.life = aura.life.wrapping_sub(1);
            }
            if aura.delay != 0 {
                aura.delay -= 1;
            }
        }
        ram.write(id + 32, bytes_of(&aura))?;
    }
    if (!external && aura.delay != 0) || scene.running || host.tasks.gameplay_suspended() {
        return Ok(());
    }
    for half in 0..=scene.frame.split as usize {
        let mut view = scene.frame.view(ram, half)?;
        let eye = scene.frame.eye(ram, half)?;
        aura.draw(&mut view, Vec3::from_slice(&eye), gold);
        scene.frame.append(ram, &view)?;
    }
    Ok(())
}
