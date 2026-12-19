use super::*;
use crate::{
    effects::Frame,
    host::Memory,
    model::joint,
    pool::Pool,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Scene {
    pub frame: Frame,
    pub stage: i32,
    pub layout: i32,
    pub mode: i32,
    event: i32,
    pub rendering: u32,
    mission: u32,
    player: u32,
    index: u32,
    activity: crate::terrain::Activity,
    matrix: u32,
    destination: u32,
}

impl Scene {
    pub fn hide_storm(&self) -> bool {
        self.layout == 2 && self.mission & 1 != 0 && self.event == 4
    }
}

impl Weather {
    pub fn layer(&self, id: u32) -> crate::EffectLayer {
        use crate::EffectLayer;
        match self.tasks.get(&id) {
            Some(
                Layer::Crystals(_)
                | Layer::Temple(_)
                | Layer::Steam(_)
                | Layer::Motes(_)
                | Layer::SceneSmoke(_)
                | Layer::SmokeWind(_)
                | Layer::Petals(_)
                | Layer::Maples(_),
            )
            | None => EffectLayer::None,
            Some(Layer::Tracks(_)) => EffectLayer::Tracks,
            _ => EffectLayer::Precipitation,
        }
    }

    pub fn start(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        rng: &mut Random,
        [kind, addr, data, extra]: [u32; 4],
    ) -> Result<u32> {
        let [callback, alternate] = ram.read::<[u32; 2]>(addr)?;
        let mut add = |ram: &mut Memory<'_>, layer: Layer| {
            let (label, size) = match &layer {
                Layer::SceneSmoke(_) => (*b"SMOK", 1120),
                Layer::SmokeWind(_) => (*b"WIND", 100),
                Layer::Motes(_) => (*b"Dust", 36),
                Layer::Crystals(_) => (*b"CWin", 2144),
                Layer::Temple(_) => (*b"WWin", 6752),
                Layer::Petals(_) => (*b"Cher", 1028),
                Layer::Maples(_) => (*b"Mapl", 804),
                Layer::Mist(..) => (*b"Mist", 2112),
                Layer::Haze(..) => (*b"Haze", 1424),
                Layer::Snow(..) => (*b"Snow", 7180),
                Layer::Steam(_) => (*b"Yuge", 8632),
                Layer::Tracks(_) => (*b"Asia", 13480),
                Layer::Spray(_) => (*b"sibu", 224),
                Layer::Dust(_) => (*b"SDus", 276),
            };
            let (priority, group, alternate) = match &layer {
                Layer::Tracks(_) => (8999, 17, alternate),
                Layer::Dust(_) => (23000, 2, alternate),
                Layer::SmokeWind(_) => (24998, 2, extra),
                Layer::SceneSmoke(_) => (24999, 2, alternate),
                _ => (23000, 17, alternate),
            };
            let id = tasks.schedule(
                ram,
                pool,
                Spec {
                    callback,
                    alternate,
                    label,
                    size,
                    priority,
                    group,
                },
            )?;
            self.tasks.insert(id, layer);
            Ok::<_, String>(id)
        };
        match kind {
            0 => add(
                ram,
                Layer::Mist(Vec3::ZERO, Box::new([cloud::Vapor::default(); 48])),
            ),
            1 => add(ram, Layer::Haze(Vec3::ZERO, Box::default())),
            2 => {
                let id = add(ram, Layer::Snow(Vec3::ZERO, Box::default()))?;
                add(ram, Layer::Steam(Box::new([cloud::Vapor::default(); 200])))?;
                let scale = if extra == 1 { 0.85 } else { 1. };
                add(
                    ram,
                    Layer::Tracks(Box::new(tracks::Tracks::new(data, scale))),
                )?;
                Ok(id)
            }
            3 | 4 => {
                let p = Vec3::from_array(ram.read(data)?);
                let style = if kind == 4 {
                    kick::Kind::Fine
                } else if extra as i16 != 0 {
                    kick::Kind::Spread
                } else {
                    kick::Kind::Normal
                };
                add(ram, Layer::Spray(kick::Spray::new(p, style)))?;
                let id = add(ram, Layer::Dust(kick::Dust::new(p)))?;
                ram.write(data + 12, bytes_of(&1f32))?;
                Ok(id)
            }
            5 => {
                let eye = Vec3::from_array(ram.read(data)?);
                let target = Vec3::from_array(ram.read(data + 64)?);
                let center = eye + normalize(target - eye) * 300.;
                add(
                    ram,
                    Layer::Petals(Box::new(season::Leaves::cherry(center, rng))),
                )
            }
            6 => add(ram, Layer::Maples(Box::default())),
            7 => {
                let id = add(ram, Layer::Motes(Box::default()))?;
                pool.allocate(ram, id + 32, 2 * 272)?;
                Ok(id)
            }
            8 => add(ram, Layer::Crystals(Box::default())),
            9 => add(ram, Layer::Temple(Box::default())),
            10 => add(ram, Layer::SmokeWind(smoke::Wind::new(data & 2 != 0, rng))),
            11 => add(
                ram,
                Layer::SceneSmoke(Box::new(smoke::SceneSmoke::new(data, extra, rng))),
            ),
            _ => Err("Unknown RFD weather task".into()),
        }
    }

    pub fn run(
        &mut self,
        ram: &mut Memory<'_>,
        world: World<'_>,
        [id, addr, flags, _]: [u32; 4],
    ) -> Result<u32> {
        let advance = flags & 1 != 0;
        let current = self.tasks.get(&id);
        if flags & 2 != 0
            && (advance || matches!(current, Some(Layer::SceneSmoke(_))))
            && !matches!(current, Some(Layer::Motes(_)))
        {
            self.tasks.remove(&id);
            return Ok(1);
        }
        let draft = match current {
            Some(Layer::SceneSmoke(smoke)) => match self.tasks.get(&smoke.wind) {
                Some(Layer::SmokeWind(wind)) => Some(*wind),
                _ => None,
            },
            _ => None,
        };
        let Some(layer) = self.tasks.get_mut(&id) else {
            return Ok(1);
        };
        let World {
            terrain,
            collision,
            tables,
            ambient,
            ripples,
            regions,
            pool,
            rng,
        } = world;
        let Scene {
            frame,
            stage,
            layout,
            event,
            mission,
            player,
            index,
            activity,
            mode,
            matrix,
            destination,
            ..
        } = ram.read(addr)?;
        let mut view = frame.view(ram, 0)?;
        let wind = frame.wind(ram)?;
        let camera = frame.camera(ram, 0)?;
        let ahead = |distance| camera.eye + normalize(camera.target - camera.eye) * distance;
        let mut finished = false;
        let visible = |p| activity.visible(p, terrain, regions);
        match layer {
            Layer::SmokeWind(wind) => {
                if advance {
                    let hero = if wind.regional {
                        Some(Vec3::from_array(ram.read(player + 600)?))
                    } else {
                        None
                    };
                    wind.advance(rng, hero);
                }
            }
            Layer::SceneSmoke(smoke) => {
                if advance && mode == 0 {
                    smoke.follow(
                        Vec3::from_array(ram.read(smoke.anchor)?),
                        camera.eye,
                        frame.primary_yaw(ram)?,
                    );
                }
                ram.write(destination, bytes_of(&smoke.projection(ram.read(matrix)?)))?;
                if advance {
                    smoke.advance(
                        &mut view,
                        rng,
                        &draft.ok_or("Missing RFD scene smoke wind")?,
                        ambient,
                    );
                } else {
                    smoke.redraw(&mut view);
                }
            }
            Layer::Crystals(groups) => {
                for (group, site) in groups.iter_mut().zip(&ambient.crystals) {
                    group.crystals(site, &mut view, advance, rng, visible);
                }
            }
            Layer::Temple(groups) => {
                for (group, site) in groups.iter_mut().zip(&ambient.temple) {
                    group.temple(site, &mut view, advance, rng, visible);
                }
            }
            Layer::Motes(groups) => {
                // The stage checks for shutdown in draw, after the final update.
                let sites = ambient.dust.map(Vec3::from_array);
                let visible = sites.map(visible);
                if advance {
                    for (i, group) in groups.iter_mut().enumerate() {
                        if visible[i] {
                            group.tick(sites[i], rng);
                        }
                    }
                }
                if flags & 2 != 0 {
                    pool.free(ram, id + 32)?;
                    self.tasks.remove(&id);
                    return Ok(1);
                }
                // Before the first puff the source reads unwritten depth and W.
                let mut test = [0.; 4];
                for (i, group) in groups.iter().enumerate() {
                    if visible[i] {
                        group.draw(&mut view, &mut test);
                    }
                }
            }
            Layer::Petals(leaves) => {
                if advance {
                    leaves.petals(ahead(300.), wind, rng, ripples);
                }
                leaves.draw(&mut view, None);
            }
            Layer::Maples(leaves) => {
                if advance {
                    leaves.maples(ahead(200.), wind, rng);
                }
                leaves.draw(&mut view, Some(&ambient.maple_regions));
            }
            Layer::Mist(center, vapor) => {
                if advance {
                    *center = ahead(200.);
                    let mut last = None;
                    let mut ground = |p| {
                        let (h, hit) = collision.mist_height(terrain, p, stage == 7);
                        last = hit.or(last);
                        h
                    };
                    for v in vapor.iter_mut() {
                        v.mist(*center, stage == 7, wind, rng, &mut ground);
                    }
                    if let Some(hit) = last {
                        ram.write(index, bytes_of(&hit))?;
                    }
                }
                cloud::draw_mist(vapor, &mut view, stage, *center);
            }
            Layer::Haze(center, vapor) => {
                if advance {
                    *center = ahead(200.);
                    for v in vapor.iter_mut() {
                        v.haze(*center, wind, rng);
                    }
                }
                let hidden = mission & 1 != 0 && layout == 1 && stage == 9 && event == 3;
                if !hidden && mission & 2 == 0 {
                    cloud::draw_haze(vapor, &mut view);
                }
            }
            Layer::Snow(center, layer) => {
                if advance {
                    *center = ahead(400.);
                    layer.tick(*center, wind, terrain, rng);
                }
                layer.draw(*center, tables, &mut view);
            }
            Layer::Steam(vapor) => {
                let p = Vec3::from_array(ram.read(player + 600)?);
                if !(5850. ..8100.).contains(&p.x) || p.z >= -22500. {
                    return Ok(0);
                }
                if advance && camera.eye.distance(cloud::POOL) <= 2500. {
                    for v in vapor.iter_mut() {
                        v.steam(wind, rng);
                    }
                }
                if camera.eye.distance_squared(cloud::POOL) <= 2500. * 2500. {
                    cloud::draw_steam(vapor, &mut view);
                }
            }
            Layer::Tracks(tracks) => {
                let model = tracks.actor + 160;
                if advance {
                    let pose = tracks::Pose {
                        p: Vec3::from_array(ram.read(model + 112)?),
                        angles: Vec3::from_array(ram.read(model + 128)?),
                    };
                    tracks.tick(pose, &mut self.previous, tables, terrain, |i| {
                        joint(ram, model, i)
                    })?;
                }
                if ram.read::<u8>(tracks.actor + 912)? == 0 {
                    tracks.draw(&mut view);
                }
            }
            Layer::Spray(spray) => {
                if advance {
                    if !spray.started {
                        spray.start(rng);
                        return Ok(0);
                    }
                    finished = spray.tick();
                }
                spray.draw(&mut view);
            }
            Layer::Dust(dust) => {
                if advance {
                    if dust.life == 0 {
                        self.tasks.remove(&id);
                        return Ok(1);
                    }
                    if dust.life == 40 {
                        ram.write(id + 26, &[17])?;
                        dust.start(rng);
                        return Ok(0);
                    }
                    dust.tick(wind);
                }
                dust.draw(&mut view);
            }
        }
        frame.append(ram, &view)?;
        if finished {
            self.tasks.remove(&id);
        }
        Ok(u32::from(finished))
    }
}
