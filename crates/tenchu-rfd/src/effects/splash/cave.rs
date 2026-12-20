//! Cave water and reflected light follow three different activity tests.
//! Falling water uses the target, crystals the eye, and drips the player.
use super::{
    Activity, Host, Material, Memory, Pod, Random, Scene, Spec, Tasks, Vec3, Vec4, Vector, Vertex,
    View, Zeroable, bytes_of, callback, op,
};
use crate::{effects::scatter, terrain::normalize};
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Drips {
    origin: u32,
    position: [Vector; 10],
    ground: [f32; 10],
    speed: [f32; 10],
    delay: [i16; 10],
    phase: [i16; 10],
}

impl Drips {
    fn advance<S>(&mut self, host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
        for i in 0..10 {
            let p = &mut self.position[i];
            match self.phase[i] {
                0 => {
                    let origin = ram.read::<Vector>(self.origin)?;
                    let offset = Vec4::new(
                        (host.rng.unit() - 0.5) * 1000.,
                        -800.,
                        (host.rng.unit() - 0.5) * 1000.,
                        0.,
                    );
                    *p = (Vec4::from_array(origin) + offset).to_array();
                    self.ground[i] = host.terrain.height(Vec3::from_slice(p), false).0;
                    self.speed[i] = 0.;
                    self.delay[i] = host.rng.below(50) as i16;
                    self.phase[i] = 1;
                }
                1 if self.delay[i] == 0 => self.phase[i] = 2,
                2 => {
                    if self.speed[i] < 12. {
                        self.speed[i] += 0.5;
                    }
                    p[1] += self.speed[i];
                    if p[1] >= self.ground[i] {
                        p[1] = self.ground[i];
                        if p[2] > -16000. {
                            let stage = ram.read::<u16>(host.layout.stage)?.into();
                            crate::effects::ripple::at(host, ram, *p, stage, false)?;
                        }
                        self.phase[i] = 0;
                    } else if p[1] > ram.read::<f32>(self.origin + 16)? + 200. {
                        // Retail compares Y with the previous X.
                        self.phase[i] = 0;
                    }
                }
                _ => {}
            }
            if self.delay[i] != 0 {
                self.delay[i] -= 1;
            }
        }
        Ok(())
    }

    fn draw(&self, view: &mut View) {
        for (&[x, y, z, _], delay) in self.position.iter().zip(self.delay) {
            if delay != 0 || z <= -16000. {
                continue;
            }
            let (depth, outside) = view.test_point([x, -y, z, 1.]);
            if !outside {
                let left = 64.5 / 256.;
                let right = 95.5 / 256.;
                let top = 0.5 / 256.;
                let bottom = 31.5 / 256.;
                let positions = std::array::from_fn(|j| {
                    Vec3::new([x - 4., x + 4.][j % 2], [-y, -y + 40.][j / 2], z)
                });
                view.world_quad(
                    depth,
                    Material::Alpha(4),
                    positions,
                    [[left, top], [right, top], [left, bottom], [right, bottom]],
                    [0x20606060; 4],
                );
            }
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Column {
    position: [Vector; 20],
    velocity: [Vector; 20],
    tile: [i16; 20],
    size: [f32; 20],
    alpha: [u8; 20],
    timer: [i16; 20],
    phase: [i16; 20],
}

impl Column {
    fn advance(&mut self, center: Vector, height: f32, rng: &mut Random) {
        for i in 0..20 {
            let falling = i < 14;
            let p = &mut self.position[i];
            let v = &mut self.velocity[i];
            if self.phase[i] == 0 {
                *p = (Vec4::from_array(center) + Vec4::from_array(scatter(rng, 10.))).to_array();
                if falling {
                    p[1] -= height;
                    *v = [0., 2., 0., 0.];
                    self.size[i] = rng.unit() * 5. + 5.;
                } else {
                    *v = [
                        (rng.unit() - 0.5) * 2.5,
                        rng.unit() - 2.,
                        (rng.unit() - 0.5) * 2.5,
                        0.,
                    ];
                    self.size[i] = rng.unit() * 10. + 10.;
                }
                self.tile[i] = rng.below(4) as i16;
                let time = if falling {
                    let length = (height * 0.1) as i32;
                    rng.below(length) + length
                } else {
                    rng.below(40) + 60
                };
                self.timer[i] = time as i16;
                self.alpha[i] = if falling { 68 } else { (time * 2) as u8 };
                self.phase[i] = 1;
            } else {
                if v[1] < 9.6 {
                    v[1] += 0.1;
                }
                *p = (Vec4::from_array(*p) + Vec4::from_array(*v)).to_array();
                if p[1] > center[1] {
                    self.phase[i] = 0;
                }
                if !falling {
                    if self.timer[i] % 10 == 0 && self.tile[i] < 3 {
                        self.tile[i] += 1;
                    }
                    self.alpha[i] = self.timer[i] as u8;
                }
                self.size[i] += if falling { 0.1 } else { 0.5 };
                if self.timer[i] != 0 {
                    self.timer[i] -= 1;
                } else {
                    self.phase[i] = 0;
                }
            }
        }
    }

    fn draw(&self, view: &mut View) {
        for i in 0..20 {
            let u = (f32::from(self.tile[i]) * 48. + 64.5) / 256.;
            let uv = [u, 160.5 / 256., u + 47.5 / 256., 207.5 / 256.];
            let color = u32::from(self.alpha[i]) << 24 | 0x808080;
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                Vertex::square(self.size[i], uv),
                color,
                Material::Add(4),
            );
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Glisten {
    center: Vector,
    position: Vector,
    material: u8,
    pad: [u8; 3],
    angle: f32,
    core: f32,
    rays: f32,
    timer: i16,
    interval: i16,
    delay: i16,
    phase: i16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Crystals {
    center: [Vector; 30],
    position: [Vector; 30],
    angle: [f32; 30],
    core: [f32; 30],
    rays: [f32; 30],
    timer: [i16; 30],
    interval: [i16; 30],
    phase: [i16; 30],
}

impl Glisten {
    fn pulse(&mut self, rng: &mut Random, ground: bool) {
        match self.phase {
            0 => {
                self.angle = (rng.unit() - 0.5) * std::f32::consts::PI;
                self.core = rng.unit() * 3. + 3.;
                self.rays = 3.;
                self.interval = (rng.below(15) + 10) as i16;
                self.timer = self.interval * 3;
                self.phase = 1;
            }
            1 | 2 => {
                if self.phase == 1 {
                    self.core += 0.25;
                } else {
                    self.core = (self.core - 0.5).max(0.);
                }
                self.rays += 0.7;
                if self.timer > self.interval * (3 - self.phase) {
                    self.timer -= 1;
                } else {
                    self.phase += 1;
                }
            }
            _ => {
                self.core = 0.;
                self.rays = (self.rays - 1.2).max(0.);
                if self.timer != 0 {
                    self.timer -= 1;
                } else {
                    if ground {
                        self.delay = rng.below(60) as i16;
                    }
                    self.phase = 0;
                }
            }
        }
    }

    fn draw(&self, view: &mut View, color: u32) {
        if self.phase == 0 {
            return;
        }
        let position = Vec3::from_slice(&self.position);
        let mut p = [0., 0., 0., 1.];
        let material = Material::Add(4);
        let shape = |x| Vertex::square(self.core, [x, 64.5, x + 31., 95.5].map(|v| v / 256.));
        if !view.project_card(position, shape(128.5), color, material, false, &mut p) {
            return;
        }
        let x = self.angle.cos() * self.rays;
        let y = self.angle.sin() * self.rays;
        let mut rays = shape(160.5);
        for (v, (u, w)) in rays.iter_mut().zip([(-x, -y), (y, -x), (-y, x), (x, y)]) {
            v.x = u;
            v.y = w;
        }
        // Feed the first pass's transformed center into the second.
        view.project_card(position, rays, color, material, false, &mut p);
    }
}

fn schedule<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    label: [u8; 4],
    size: u32,
    update: u32,
    draw: u32,
) -> Result<u32> {
    host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label,
            size,
            group: 17,
            priority: 23000,
            callback: callback(update),
            alternate: callback(draw),
        },
    )
}

pub(crate) fn drips<S>(host: &mut Host<S>, ram: &mut Memory<'_>, origin: u32) -> Result<()> {
    let id = schedule(
        host,
        ram,
        *b"sizu",
        32 + size_of::<Drips>() as u32,
        op::StepDrips,
        op::DrawDrips,
    )?;
    ram.write(id + 32, bytes_of(&origin))
}

// The original task stores the active flags after two table pointers,
// 45 origins and 45 heights. Columns start on the next four-byte boundary.
const ACTIVE: u32 = 40 + 45 * 20;
const COLUMNS: u32 = ACTIVE + 92;
pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    schedule(
        host,
        ram,
        *b"Glis",
        32 + size_of::<Glisten>() as u32,
        op::StepGlisten,
        op::DrawGlisten,
    )?;
    let id = schedule(
        host,
        ram,
        *b"Crys",
        32 + size_of::<Crystals>() as u32,
        op::StepCrystals,
        op::DrawCrystals,
    )?;
    ram.write(id + 32, bytes_of(&host.files.splash.crystals))?;
    schedule(
        host,
        ram,
        *b"WDro",
        COLUMNS + 45 * size_of::<Column>() as u32,
        op::StepCaveWater,
        op::DrawCaveWater,
    )?;
    Ok(())
}

fn columns<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    let target = scene.frame.camera(ram, 0)?.target;
    let mut view = scene.frame.view(ram, 0)?;
    for (i, &(center, height)) in host.files.splash.falls.iter().enumerate() {
        let flag = id + ACTIVE + i as u32 * 2;
        if advance {
            let active = target.distance(Vec3::from_slice(&center)) < 3000.;
            ram.write(flag, bytes_of(&i16::from(active)))?;
        }
        if ram.read::<i16>(flag)? == 0 {
            continue;
        }
        let address = id + COLUMNS + (i * size_of::<Column>()) as u32;
        let mut col = ram.read::<Column>(address)?;
        if advance {
            col.advance(center, height, &mut host.rng);
            ram.write(address, bytes_of(&col))?;
        }
        col.draw(&mut view);
    }
    scene.frame.append(ram, &view)
}

fn ground<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    let mut g = ram.read::<Glisten>(id + 32)?;
    if advance {
        if g.phase == 0 && g.delay != 0 {
            g.delay -= 1;
        } else {
            if g.phase == 0 {
                let camera = scene.frame.camera(ram, 0)?;
                let center = camera.eye + normalize(camera.target - camera.eye) * 400.;
                g.center = center.extend(1.).to_array();
                let mut p = center
                    + Vec3::new(
                        (host.rng.unit() - 0.5) * 800.,
                        -100.,
                        (host.rng.unit() - 0.5) * 800.,
                    );
                let (y, material) = host.terrain.height(p, true);
                if let Some(value) = material {
                    g.material = value;
                }
                p.y = y - 10.;
                g.position = p.extend(1.).to_array();
            }
            g.pulse(&mut host.rng, true);
        }
        ram.write(id + 32, bytes_of(&g))?;
    }
    if host.files.stage(4)?.material(g.material) == 2 {
        scene.frame.primary(ram, |view| g.draw(view, 0x1a9676bc))?;
    }
    Ok(())
}

fn crystals<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    let mut field = ram.read::<Crystals>(id + 32)?;
    let eye = Vec3::from_slice(&scene.frame.eye(ram, 0)?);
    let area = Activity::sample(host, ram)?;
    let mut view = scene.frame.view(ram, 0)?;
    for (i, center) in field.center.iter().enumerate() {
        let p = Vec3::from_slice(center);
        if p.distance_squared(eye) > 9_000_000.
            || !area.visible(p, &host.terrain, &host.files.regions)
        {
            continue;
        }
        let mut g = Glisten {
            position: field.position[i],
            angle: field.angle[i],
            core: field.core[i],
            rays: field.rays[i],
            interval: field.interval[i],
            timer: field.timer[i],
            phase: field.phase[i],
            ..Glisten::zeroed()
        };
        if advance {
            if g.phase == 0 {
                g.position = (Vec4::from_array(*center)
                    + Vec4::from_array(scatter(&mut host.rng, 120.)))
                .to_array();
            }
            g.pulse(&mut host.rng, false);
            field.position[i] = g.position;
            field.angle[i] = g.angle;
            field.core[i] = g.core;
            field.rays[i] = g.rays;
            field.interval[i] = g.interval;
            field.timer[i] = g.timer;
            field.phase[i] = g.phase;
        }
        g.draw(&mut view, 0x349676bc);
    }
    if advance {
        ram.write(id + 32, bytes_of(&field))?;
    }
    scene.frame.append(ram, &view)
}

pub(crate) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<()> {
    let advance = matches!(
        service,
        op::StepDrips | op::StepCaveWater | op::StepGlisten | op::StepCrystals
    );
    if advance && scene.end {
        return Tasks::destroy(ram, id);
    }
    match service {
        op::StepDrips | op::DrawDrips => {
            let mut d = ram.read::<Drips>(id + 32)?;
            if advance {
                d.advance(host, ram)?;
                ram.write(id + 32, bytes_of(&d))?;
            }
            scene.frame.primary(ram, |view| d.draw(view))
        }
        op::StepCaveWater | op::DrawCaveWater => columns(host, ram, id, scene, advance),
        op::StepGlisten | op::DrawGlisten => ground(host, ram, id, scene, advance),
        op::StepCrystals | op::DrawCrystals => crystals(host, ram, id, scene, advance),
        _ => unreachable!(),
    }
}
