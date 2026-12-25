use super::*;
use crate::{render_mesh, visuals::write_texture};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};
use tenchu_assets::{
    model::Part,
    texture::{Vram, rgba8},
};
use tenchu_core::{game::Game, math::Matrix};

struct Obj {
    file: BufWriter<File>,
    count: usize,
    material: String,
}

impl Obj {
    fn new(dir: &Path, name: &str, mtl: &str) -> io::Result<Self> {
        let mut file = BufWriter::new(File::create_new(dir.join(name))?);
        writeln!(file, "# Level Studio. Metres, Y up\nmtllib {mtl}")?;
        Ok(Self {
            file,
            count: 0,
            material: String::new(),
        })
    }

    fn material(&mut self, name: &str) -> io::Result<()> {
        if self.material != name {
            writeln!(self.file, "usemtl {name}")?;
            self.material = name.into();
        }
        Ok(())
    }

    fn face(&mut self, indices: [usize; 3], texture: bool) -> io::Result<()> {
        // Reflection across Y reverses the winding.
        let [a, b, c] = indices.map(|i| i + self.count + 1);
        if texture {
            writeln!(self.file, "f {a}/{a} {c}/{c} {b}/{b}")
        } else {
            writeln!(self.file, "f {a} {c} {b}")
        }
    }

    fn vertex(
        &mut self,
        [x, y, z]: [f32; 3],
        [r, g, b]: [u8; 3],
        divisor: f32,
        [u, v]: [f32; 2],
    ) -> io::Result<()> {
        writeln!(
            self.file,
            "v {:.6} {:.6} {:.6} {:.5} {:.5} {:.5}\nvt {:.7} {:.7}",
            x / 100.,
            -y / 100.,
            z / 100.,
            f32::from(r) / divisor,
            f32::from(g) / divisor,
            f32::from(b) / divisor,
            u,
            1. - v
        )
    }

    fn collision(&mut self, points: &[[f32; 3]], material: &str) -> io::Result<()> {
        self.material(material)?;
        for &[x, y, z] in points {
            writeln!(
                self.file,
                "v {:.6} {:.6} {:.6}",
                x / 100.,
                -y / 100.,
                z / 100.
            )?;
        }
        self.face([0, 1, 2], false)?;
        if points.len() == 4 {
            self.face([1, 3, 2], false)?;
        }
        self.count += points.len();
        Ok(())
    }
}

fn flags(attributes: u32) -> String {
    let kind = if attributes & WALL == 0 {
        "t1"
    } else if attributes & FLOOR == 0 {
        "wall"
    } else {
        "solid"
    };
    format!("{kind}_{:04x}", attributes as u16)
}

fn collision(dir: &Path, terrain: &AreaMap, faces: Option<&[Triangle]>) -> Result<()> {
    let mut names = BTreeSet::new();
    let mut write = || -> io::Result<()> {
        let mut obj = Obj::new(dir, "collision.obj", "collision.mtl")?;
        if let Some(faces) = faces {
            for t in faces {
                let name = flags(t.attributes);
                obj.collision(&t.points, &name)?;
                names.insert(name);
            }
        } else {
            // Match CONFLICT.C's inclusive footprint and 4x4 occupancy mask.
            for row in &terrain.rows {
                for i in 0..row.count {
                    let n = terrain.node(row.list + i * 16).map_err(io::Error::other)?;
                    let [x, z, end_x, end_z] = n.bounds.map(i32::from);
                    let [left, back, right, front] = row.bounds.map(i32::from);
                    let point = |x: f32, z: f32| {
                        let p = Vec3::new(x * 10., 0., z * 10.);
                        [x, mesh::height(n, p, false) / 10., z]
                    };
                    // MCD repeats nodes across grid cells. Each row's priority
                    // order applies only within its cell, even for broad floors.
                    let ordered = terrain.grid.is_some() && n.attributes & 0x2000 != 0;
                    let step = if n.division == u16::MAX || n.division == 0 {
                        4
                    } else {
                        1
                    };
                    for v in (0..4).step_by(step as usize) {
                        for u in (0..4).step_by(step as usize) {
                            let solid = n.division & (1 << (v * 4 + u)) != 0;
                            if !solid && !ordered {
                                continue;
                            }
                            let split = |start: i32, end: i32, offset: i32| {
                                start + ((end - start + 1) * offset + 3) / 4
                            };
                            let x1 = split(x, end_x, u).max(left);
                            let z1 = split(z, end_z, v).max(back);
                            let x2 = split(x, end_x, u + step).min(right + 1);
                            let z2 = split(z, end_z, v + step).min(front + 1);
                            if x1 >= x2 || z1 >= z2 {
                                continue;
                            }
                            // Height queries use integer centimetres. Leave the
                            // exclusive edge to the next face at that coordinate.
                            let [x1, z1, x2, z2] =
                                [x1 as f32, z1 as f32, x2 as f32 - 0.2, z2 as f32 - 0.2];
                            let name = flags(u32::from(n.attributes | if solid { 0 } else { 2 }));
                            obj.collision(
                                &[point(x1, z1), point(x2, z1), point(x1, z2), point(x2, z2)],
                                &name,
                            )?;
                            names.insert(name);
                        }
                    }
                }
            }
        }
        obj.file.flush()
    };
    write().map_err(|e| e.to_string())?;
    let mut library = String::new();
    for name in names {
        let raw = u16::from_str_radix(name.split_once('_').unwrap().1, 16).unwrap();
        let color = if name.starts_with("wall_") {
            "0.45 0.45 0.6"
        } else if raw & 0x300 != 0 {
            "0.95 0.15 0.1"
        } else if raw & 4 != 0 {
            "0.12 0.5 1"
        } else if raw & 8 != 0 {
            "0.6 0.4 0.2"
        } else {
            "0.2 0.8 0.65"
        };
        library.push_str(&format!("newmtl {name}\nKd {color}\n\n"));
    }
    fs::write(dir.join("collision.mtl"), library).map_err(|e| e.to_string())
}

// Only copy the referenced UV rectangles. A whole PSX page can contain
// unrelated palettes, HUD graphics and other assets in adjacent tiles.
#[derive(Default)]
struct Pages(BTreeMap<(u16, u16, bool), Vec<[u8; 4]>>);

impl Pages {
    fn part(&mut self, obj: &mut Obj, model: &Part, matrix: Matrix) -> io::Result<()> {
        for g in &model.geometry {
            for f in render_mesh::draw_tmd_faces(g) {
                let mut divisor = 255.;
                if let Some(tex) = f.texture {
                    divisor = 128.;
                    let page = tex.page & 0x19f;
                    let palette = if page & 0x100 != 0 { 0 } else { tex.palette };
                    let mut rect = [255, 255, 0, 0];
                    for c in &f.corners {
                        for i in 0..2 {
                            rect[i] = rect[i].min(c.uv[i]);
                            rect[i + 2] = rect[i + 2].max(c.uv[i]);
                        }
                    }
                    self.0
                        .entry((page, palette, f.translucent))
                        .or_default()
                        .push(rect);
                    obj.material(&page_name(page, palette, f.translucent))?;
                } else {
                    obj.material("plain")?;
                }
                for c in &f.corners {
                    let point = matrix
                        .transform(g.vertices[c.vertex as usize])
                        .to_array()
                        .map(|x| x as f32 / 10.);
                    obj.vertex(
                        point,
                        c.color,
                        divisor,
                        c.uv.map(|v| (f32::from(v) + 0.5) / 256.),
                    )?;
                }
                for t in render_mesh::face_order(f).chunks_exact(3) {
                    obj.face([t[0], t[1], t[2]], true)?;
                }
                obj.count += f.corners.len();
            }
        }
        Ok(())
    }

    fn write(self, vram: &Vram, dir: &Path, materials: &mut String) -> Result<()> {
        for ((page, palette, alpha), rectangles) in self.0 {
            let name = page_name(page, palette, alpha);
            let mut pixels = vec![0; 256 * 256 * 4];
            let mut mask = [0u64; 1024];
            for [u, v, right, bottom] in rectangles {
                for y in v..=bottom {
                    for x in u..=right {
                        let index = usize::from(y) * 256 + usize::from(x);
                        let bit = 1u64 << (index % 64);
                        if mask[index / 64] & bit != 0 {
                            continue;
                        }
                        mask[index / 64] |= bit;
                        let mut rgba =
                            rgba8(vram.authored_texel(page, palette, [x.into(), y.into()]));
                        if rgba[3] > 0 && !alpha {
                            rgba[3] = 255;
                        }
                        pixels[4 * index..4 * index + 4].copy_from_slice(&rgba);
                    }
                }
            }
            write_texture(dir, &name, [256, 256], &pixels)?;
            material(materials, &name, &name);
        }
        Ok(())
    }
}

fn page_name(page: u16, palette: u16, alpha: bool) -> String {
    format!("page_{page:03x}_{palette:04x}_{}", u8::from(alpha))
}

fn material(mtl: &mut String, name: &str, image: &str) {
    mtl.push_str(&format!(
        "newmtl {name}\nKd 1 1 1\nmap_Kd textures/{image}.png\n\n"
    ));
}

fn scene(obj: &mut Obj, scene: &Scene, dir: &Path, materials: &mut String) -> Result<()> {
    let mut ids = BTreeMap::new();
    let mut saved = BTreeSet::new();
    let mut defined = BTreeSet::new();
    for chunk in &scene.chunks {
        for triangle in &chunk.triangles {
            // A single image can be shared by opaque and blended passes.
            let key = (triangle.texture, triangle.translucent);
            let pass = match ids.entry(key) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    let image = &scene.textures[triangle.texture];
                    let name =
                        tenchu_assets::pixels::image_id(image.size.map(|s| s as u16), &image.rgba);
                    if saved.insert(name.clone()) {
                        write_texture(dir, &name, image.size, &image.rgba)?;
                    }
                    let mode = if triangle.translucent {
                        "blend"
                    } else {
                        "opaque"
                    };
                    let pass = format!("studio_{mode}_{name}");
                    if defined.insert(pass.clone()) {
                        material(materials, &pass, &name);
                    }
                    entry.insert(pass)
                }
            };
            obj.material(pass).map_err(|e| e.to_string())?;
            for v in triangle.vertices {
                obj.vertex(v.position, v.color, 128., v.uv)
                    .map_err(|e| e.to_string())?;
            }
            obj.face([0, 1, 2], true).map_err(|e| e.to_string())?;
            obj.count += 3;
        }
    }
    Ok(())
}

fn art(dir: &Path, game: &Game, added: usize) -> Result<()> {
    fs::create_dir(dir.join("textures")).map_err(|e| e.to_string())?;
    let mission = &game.mission;
    let mut materials = "newmtl plain\nKd 1 1 1\n\n".to_string();
    let mut obj = Obj::new(dir, "art.obj", "art.mtl").map_err(|e| e.to_string())?;
    let mut pages = Pages::default();
    if let Some(map) = &mission.darkness {
        scene(&mut obj, map, dir, &mut materials)?;
    } else {
        for part in mission.map.iter() {
            let matrix = Matrix {
                translation: part.position.map(|v| i32::from(v) * 10).into(),
                ..Default::default()
            };
            pages
                .part(&mut obj, part, matrix)
                .map_err(|e| e.to_string())?;
        }
    }
    let placements = mission
        .placements
        .len()
        .checked_sub(added)
        .ok_or("Stale Studio preview")?;
    // TRIAL builds terrain out of placements. Campaign props stay separate
    // so replacing a campaign's terrain does not duplicate them.
    if mission.trial.is_none() && placements > 0 {
        obj.file.flush().map_err(|e| e.to_string())?;
        obj = Obj::new(dir, "props.obj", "art.mtl").map_err(|e| e.to_string())?;
    }
    for p in &mission.placements[..placements] {
        let matrix = Matrix {
            translation: p.position.into(),
            rotation: game.math.rotate_yxz([0, p.facing as i16, 0]),
        };
        pages
            .part(&mut obj, &mission.objects[p.part], matrix)
            .map_err(|e| e.to_string())?;
    }
    obj.file.flush().map_err(|e| e.to_string())?;
    pages.write(
        mission.world_vram.as_deref().unwrap_or(&mission.vram),
        dir,
        &mut materials,
    )?;
    fs::write(dir.join("art.mtl"), materials).map_err(|e| e.to_string())
}

impl Editor {
    pub(crate) fn export_map(&self, game: &Game, parent: &Path) -> Result<PathBuf> {
        let faces = if let Some(c) = &self.project.campaign {
            let cache = self
                .campaign_cache
                .as_ref()
                .filter(|cache| cache.source == c.source)
                .ok_or("Wait for the map to load")?;
            cache
                .imported
                .as_ref()
                .map(|import| import.edited(&c.terrain))
                .transpose()?
        } else {
            None
        };
        let mut index = 1;
        let dir = loop {
            let path = parent.join(format!("Tenchu-map-{index:02}"));
            match fs::create_dir(&path) {
                Ok(()) => break path,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => index += 1,
                Err(e) => return Err(e.to_string()),
            }
        };
        art(&dir, game, self.project.scenery.len())?;
        collision(&dir, &game.mission.terrain, faces.as_deref())?;
        Ok(dir)
    }
}
