use super::{Area, Terrain, Vec3, plane_side, triangle_side};
use crate::host::{Memory, op};
use bytemuck::bytes_of;
use tenchu_assets::{Result, darkness::collision::ground};

fn xyz(ram: &Memory<'_>, address: u32) -> Result<Vec3> {
    Ok(Vec3::from_array(ram.read(address)?))
}

impl Terrain {
    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::SetTerrain => self.selector = Some(a as u8),
            op::SetAlternate => self.alternate = a != 0,
            op::ClearMaps => *self = Self::default(),
            op::LoadArea => {
                let area = Area::parse(ram.bytes(b, c as usize)?.into_owned())
                    .map_err(|e| format!("Area map {a}: {e}"))?;
                *self
                    .areas
                    .get_mut(a as usize)
                    .ok_or("Invalid RFD area slot")? = Some(area);
            }
            op::LoadGround => {
                let map = ground(&ram.bytes(b, c as usize)?)
                    .map_err(|e| format!("Height map {a}: {e}"))?;
                *self
                    .maps
                    .get_mut(a as usize)
                    .ok_or("Invalid RFD height slot")? = Some(map);
            }
            op::LookupArea => {
                let point = ram.read::<[f32; 3]>(a)?;
                let area = self.area(point, b as usize);
                return Ok(if c != 0 && area == -1 { 0 } else { area as u32 });
            }
            op::PlaneSide => return Ok(plane_side(xyz(ram, a)?, xyz(ram, b)?, xyz(ram, c)?)),
            op::AboveTerrain => {
                let p = xyz(ram, a)?;
                let height = self.height(p, false).0;
                ram.write(b, bytes_of(&height))?;
                return Ok(if p.y >= height { 0 } else { 1 });
            }
            op::TerrainHeight | op::MaterialHeight => {
                let (height, material) = self.height(xyz(ram, a)?, op == op::MaterialHeight);
                if let Some(value) = material
                    && b != 0
                {
                    ram.write(b, &[value])?;
                }
                return Ok(height.to_bits());
            }
            op::TerrainContact => {
                let point = xyz(ram, a)?;
                let [steep, mat] = ram.read::<[u32; 2]>(c)?;
                let (height, normal, material) = self.contact_at(point, f32::from_bits(d));
                if let Some(value) = material
                    && mat != 0
                {
                    ram.write(mat, &[value])?;
                }
                ram.write(steep, bytes_of(&u32::from(normal.is_some())))?;
                if let Some(normal) = normal {
                    ram.write(b, bytes_of(&normal.extend(0.).to_array()))?;
                }
                return Ok(height.to_bits());
            }
            op::TerrainWall => {
                let start: [f32; 4] = ram.read(a)?;
                let [point, normal, spacing] = ram.read::<[u32; 3]>(c)?;
                if let Some((p, n)) = self.find_wall(
                    Vec3::from_slice(&start),
                    xyz(ram, b)?,
                    f32::from_bits(d),
                    f32::from_bits(spacing),
                ) {
                    ram.write(point, bytes_of(&p.extend(start[3]).to_array()))?;
                    ram.write(normal, bytes_of(&n.extend(0.).to_array()))?;
                    return Ok(1);
                }
            }
            op::TerrainEdges => {
                let point = xyz(ram, a)?;
                if let Some((flags, crossing, normal)) = self
                    .cell(point)
                    .and_then(|cell| cell.edges(point, f32::from_bits(d), c))
                {
                    ram.write(a, bytes_of(&crossing.to_array()))?;
                    ram.write(b, bytes_of(&normal.to_array()))?;
                    return Ok(flags);
                }
            }
            op::TerrainTriangle | op::TerrainQuad => {
                let point = xyz(ram, a)?;
                let Some(cell) = self.cell(point) else {
                    return Ok(0);
                };
                let corners = cell.corners();
                if op == op::TerrainQuad {
                    for (i, v) in corners.into_iter().enumerate() {
                        ram.write(b + 16 * i as u32, bytes_of(&v.to_array()))?;
                    }
                    if c != 0 {
                        ram.write(c, &[cell.map.materials[cell.third() + 1]])?;
                    }
                } else {
                    let addresses: [u32; 3] = ram.read(b)?;
                    for (address, v) in addresses.into_iter().zip(corners) {
                        ram.write(address, bytes_of(&v.to_array()))?;
                    }
                    if c != 0 {
                        ram.write(c, bytes_of(&triangle_side(point, corners)))?;
                    }
                }
                return Ok(1);
            }
            op::ClipLine | op::ClipDiagonal => {
                let start = ram.read::<[f32; 4]>(a)?;
                let line = self.line(
                    Vec3::from_slice(&start),
                    xyz(ram, b)?,
                    op == op::ClipDiagonal,
                );
                if let Some(hit) = line.point {
                    let w = if line.result == 1 { 1.0 } else { start[3] };
                    ram.write(c, bytes_of(&hit.extend(w).to_array()))?;
                }
                if let Some(normal) = line.normal {
                    let w = if line.result == 2 { start[3] } else { 0.0 };
                    ram.write(d, bytes_of(&normal.extend(w).to_array()))?;
                }
                return Ok(line.result);
            }
            op::ClipRadius => {
                let mut center = xyz(ram, a)?;
                if c != 0 {
                    center += xyz(ram, c)?;
                }
                if let Some(hit) = self.radius(center, f32::from_bits(b)) {
                    ram.write(d, bytes_of(&hit.extend(1.0).to_array()))?;
                    return Ok(1);
                }
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}
