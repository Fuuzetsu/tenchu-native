//! Timed status effects share ten slots. A repeated cast refreshes the
//! existing particles, even when there is no free slot for another target.
use super::{Frame, Material, Vertex, View};
use crate::{
    actors::target,
    host::{Host, Memory, op},
    model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Manager {
    effects: [u32; 10],
    occupied: [i16; 10],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Puppet {
    model: u32,
    health: u32,
    center: [f32; 4],
    position: [[f32; 4]; 8],
    size: [f32; 8],
    alpha: [u8; 8],
    timer: [i16; 8],
    phase: [i16; 8],
    life: i16,
    reserved: i16,
    duration: u32,
    green: i16,
    defeated: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Handle {
    position: [f32; 4],
    size: f32,
    alpha: u8,
    padding: u8,
    phase: i16,
    life: i16,
    reserved: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Setup {
    callbacks: [u32; 2],
    manager: u32,
    source: u32,
    duration: i32,
    delay: i32,
    flags: u32,
    pal: u32,
}

const LIFE: u32 = 32 + std::mem::offset_of!(Puppet, life) as u32;

fn timing(duration: i32, delay: i32, pal: bool) -> [i16; 2] {
    if pal {
        [
            ((duration + 2) * 60 * 50 / 60) as i16,
            (delay * 50 / 60) as i16,
        ]
    } else {
        [((duration + 2) * 60) as i16, delay as i16]
    }
}

fn schedule<S, T: Pod>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [callback, alternate]: [u32; 2],
    label: [u8; 4],
    priority: i16,
    body: T,
) -> Result<u32> {
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority,
            size: 32 + size_of::<T>() as u32,
            group: 17,
            label,
        },
    )?;
    ram.write(task + 32, bytes_of(&body))?;
    Ok(task)
}

impl Manager {
    fn attach<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        address: u32,
        callbacks: [u32; 2],
        actor: u32,
        life: i16,
    ) -> Result<()> {
        let model = actor + 160;
        for (i, &effect) in self.effects.iter().enumerate() {
            if self.occupied[i] != 0 && ram.read::<u32>(effect + 32)? == model {
                return ram.write(effect + LIFE, bytes_of(&life));
            }
        }
        let Some(index) = self.occupied.iter().position(|&used| used == 0) else {
            return Ok(());
        };
        let puppet = Puppet {
            model,
            health: actor + 72,
            life,
            duration: actor + 900,
            green: 1,
            ..Puppet::zeroed()
        };
        self.effects[index] = schedule(host, ram, callbacks, *b"Pupp", 23000, puppet)?;
        self.occupied[index] = 1;
        ram.write(address + 32, bytes_of(self))
    }
}

fn apply<S>(host: &mut Host<S>, ram: &mut Memory<'_>, actor: u32, setup: Setup) -> Result<()> {
    let kind = ram.read::<u32>(actor + 816)?;
    if matches!(ram.read::<u8>(kind + 1)?, 13 | 14 | 40 | 42 | 43 | 53 | 54) {
        return Ok(());
    }
    let times = timing(setup.duration, setup.delay, setup.pal != 0);
    ram.write(actor + 900, bytes_of(&times))?;
    let mut manager: Manager = ram.read(setup.manager + 32)?;
    manager.attach(host, ram, setup.manager, setup.callbacks, actor, times[0])?;
    let flags = ram.read::<u8>(actor + 1366)? | setup.flags as u8;
    ram.write(actor + 1366, &[flags])?;
    let source = if target::player(ram, actor)? {
        if setup.flags & 2 != 0
            && let Some(active) = &mut host.tools.waves
        {
            active.poison(ram.read(actor + 915)?, setup.source);
        }
        0
    } else {
        setup.source
    };
    ram.write(actor + 920, bytes_of(&source))
}

impl Puppet {
    fn advance(&mut self, ram: &Memory<'_>, rng: &mut Random) -> Result<bool> {
        if self.life == 0
            || (self.duration != 0 && ram.read::<i16>(self.duration)? == 0)
            || ram.read::<u32>(self.model + 212)? & 0x400 != 0
        {
            return Ok(false);
        }
        if ram.read::<f32>(self.health)? > 0. {
            self.center = model::joint_point(ram, self.model, 11)?;
            self.center[1] -= 20.;
        } else {
            self.defeated = 1;
            self.life = self.life.min(30);
        }
        for i in 0..8 {
            if self.phase[i] == 0 {
                let [x, y, z, w] = self.center;
                self.position[i] = [
                    x + (rng.unit() - 0.5) * 50.,
                    y + (rng.unit() - 0.5) * 30.,
                    z + (rng.unit() - 0.5) * 50.,
                    w,
                ];
                self.size[i] = rng.unit() * 4. + 2.;
                self.timer[i] = rng.below(30) as i16;
                self.phase[i] = 1;
            } else {
                self.size[i] += 0.2;
                self.alpha[i] = (self.timer[i] << 1) as u8;
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else if self.life > 30 {
                    self.phase[i] = 0;
                }
            }
        }
        self.life = self.life.wrapping_sub(1);
        Ok(true)
    }

    fn draw(&self, view: &mut View) {
        let tint = if self.green == 1 { 0x4e9450 } else { 0x514b47 };
        for i in 0..8 {
            if self.phase[i] != 0 && self.timer[i] != 0 {
                let vertices =
                    Vertex::square(self.size[i], [128.5, 96.5, 159.5, 127.5].map(|v| v / 256.));
                view.billboard(
                    Vec3::from_slice(&self.position[i]),
                    vertices,
                    (u32::from(self.alpha[i]) << 24) | tint,
                    Material::Add(2),
                );
            }
        }
    }
}

impl Handle {
    fn advance(&mut self) {
        if self.phase == 0 {
            self.size = 40.;
            if self.life < 10 {
                self.phase = 1;
            }
        } else {
            self.size -= 0.3;
        }
        self.alpha = (self.life * 3) as u8;
        self.life -= 1;
    }

    fn draw(&self, view: &mut View) {
        let p = Vec3::from_slice(&self.position);
        let radius = self.size;
        let left = radius * 8. / 10.;
        let top = radius * 9. / 10.;
        let bottom = radius * 11. / 10.;
        let color = (u32::from(self.alpha) << 24) | 0x808080;
        for (l, r, h0, h1) in [(-left, radius, top, bottom), (-radius, left, bottom, top)] {
            let vertices = std::array::from_fn(|i| Vertex {
                x: [l, r][i % 2],
                y: [-h0, -h1, h0, h1][i],
                u: [0.5, 111.5][i / 2] / 256.,
                v: [128.5, 239.5][i % 2] / 256.,
            });
            view.billboard(p, vertices, color, Material::Add(8));
        }
    }
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    match service {
        op::StartPuppets => return schedule(host, ram, [a, 0], *b"Pman", 0, Manager::zeroed()),
        op::StepPuppets => {
            if c != 0 {
                ram.write(b, &[0; 4])?;
                Tasks::destroy(ram, a)?;
            } else {
                let mut manager: Manager = ram.read(a + 32)?;
                for (i, &effect) in manager.effects.iter().enumerate() {
                    if manager.occupied[i] != 0 && ram.read::<i16>(effect + LIFE)? <= 1 {
                        manager.occupied[i] = 0;
                    }
                }
                ram.write(a + 32, bytes_of(&manager))?;
            }
        }
        op::ApplyTimedEffect => apply(host, ram, a, ram.read(b)?)?,
        op::StartPuppet => {
            let puppet = Puppet {
                model: a,
                health: b,
                life: c as i16,
                ..Puppet::zeroed()
            };
            return schedule(host, ram, ram.read(d)?, *b"Pupp", 23000, puppet);
        }
        op::StartPuppetHandle => {
            let handle = Handle {
                position: ram.read(a)?,
                life: 30,
                ..Handle::zeroed()
            };
            return schedule(host, ram, [b, c], *b"Hand", 23000, handle);
        }
        op::StepPuppet => {
            let mut puppet: Puppet = ram.read(a + 32)?;
            if c != 0 {
                if d != 0 || !puppet.advance(ram, &mut host.rng)? {
                    Tasks::destroy(ram, a)?;
                    return Ok(0);
                }
                ram.write(a + 32, bytes_of(&puppet))?;
            }
            ram.read::<Frame>(b)?.draw_views(ram, |v| puppet.draw(v))?;
        }
        op::StepPuppetHandle => {
            let mut handle: Handle = ram.read(a + 32)?;
            if c != 0 {
                if d != 0 || handle.life == 0 {
                    Tasks::destroy(ram, a)?;
                    return Ok(0);
                }
                handle.advance();
                ram.write(a + 32, bytes_of(&handle))?;
            }
            if handle.phase != 0 {
                ram.read::<Frame>(b)?.draw_views(ram, |v| handle.draw(v))?;
            }
        }
        _ => unreachable!(),
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_delay_converts_from_frames_but_duration_includes_two_extra_seconds() {
        assert_eq!(timing(4, 17, true), [300, 14]);
        assert_eq!(timing(4, -17, true), [300, -14]);
        assert_eq!(timing(4, 17, false), [360, 17]);
    }

    #[test]
    fn the_handle_keeps_full_width_on_its_first_visible_tick() {
        let mut handle = Handle {
            life: 30,
            ..Handle::zeroed()
        };
        for _ in 0..21 {
            handle.advance();
        }
        assert_eq!(handle.phase, 0);
        handle.advance();
        assert_eq!((handle.phase, handle.size, handle.alpha), (1, 40., 27));
        handle.advance();
        assert_eq!((handle.size, handle.alpha), (39.7, 24));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn defeat_clamps_a_long_effect_before_it_can_reseed() -> Result<()> {
        let ram = Memory(&mut [0; 512]);
        let mut rng = Random(32);
        let mut puppet = Puppet {
            model: 32,
            health: 400,
            life: 99,
            phase: [1; 8],
            ..Puppet::zeroed()
        };
        assert!(puppet.advance(&ram, &mut rng)?);
        assert_eq!((puppet.defeated, puppet.life), (1, 29));
        assert_eq!(puppet.phase, [1; 8]);
        assert_eq!(rng.0, 32);
        Ok(())
    }
}
