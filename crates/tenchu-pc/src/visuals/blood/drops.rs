use super::*;
use tenchu_assets::texture::Image;

impl settings::Blood {
    pub(crate) fn drop_radius(&self) -> f32 {
        40. + f32::from(self.amount.min(200)) / 100. * 25.
    }
}

impl Drop {
    fn advance(&mut self) -> bool {
        self.previous = self.position;
        self.velocity.y += 7.0;
        self.position += self.velocity;
        self.life = self.life.saturating_sub(1);
        self.life != 0
    }
}

impl Blood {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn spray_contact(
        &mut self,
        surfaces: &Surfaces,
        start: Vec3,
        end: Vec3,
        images: &[Image],
    ) -> bool {
        self.stain(
            images,
            &Receivers {
                world: surfaces,
                hinges: Vec::new(),
            },
            start,
            end,
            self.settings.drop_radius(),
            self.settings.mark_limit(),
        )
    }

    pub(super) fn advance_drops(&mut self, tick: u64, images: &[Image], receivers: &Receivers<'_>) {
        let limit = self.settings.mark_limit();
        let radius = self.settings.drop_radius();
        let mut drops = std::mem::take(&mut self.drops);
        drops.retain_mut(|drop| {
            if !drop.advance() {
                return false;
            }
            let hit = self.stain(
                images,
                receivers,
                drop.previous,
                drop.position,
                radius,
                limit,
            );
            if hit && self.sounds.is_empty() && tick.is_multiple_of(4) {
                self.sounds
                    .push((drop.position.to_array().map(|n| n as i32).into(), 0x37));
            }
            !hit
        });
        self.drops = drops;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn step_spray(
        &mut self,
        tick: u64,
        transforms: &BTreeMap<Part, PartPose>,
        mut impact: impl FnMut(Vec3, Vec3) -> bool,
    ) {
        let settings = self.settings;
        self.emit_wounds(tick, &settings, transforms);
        self.emit_gushes(&settings, transforms);
        self.drops
            .retain_mut(|d| d.advance() && !impact(d.previous, d.position));
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn droplets(&self) -> impl Iterator<Item = (Vec3, Vec3, DropKind)> + '_ {
        self.drops.iter().map(|d| (d.position, d.velocity, d.kind))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn drop_positions(&self, alpha: f32) -> impl Iterator<Item = Vec3> + '_ {
        self.drops
            .iter()
            .map(move |d| d.previous.lerp(d.position, alpha))
    }

    pub(crate) fn append_drops(
        &self,
        camera: Matrix,
        alpha: f32,
        image: Image,
        vertices: &mut Vec<Vertex>,
    ) {
        self.append_facing_drops(rotation(camera).transpose(), alpha, image, vertices)
    }

    pub(crate) fn append_facing_drops(
        &self,
        camera: Mat3,
        alpha: f32,
        image: Image,
        vertices: &mut Vec<Vertex>,
    ) {
        for drop in &self.drops {
            let style = match drop.kind {
                DropKind::Wound => self.settings.drips,
                DropKind::Weapon => BloodStyle::Modern,
                DropKind::Gush => self.settings.gush_style,
            };
            if style == BloodStyle::Off {
                continue;
            }
            let center = drop.previous.lerp(drop.position, alpha.clamp(0.0, 1.0));
            let modern = style == BloodStyle::Modern;
            let scale = if drop.kind == DropKind::Gush {
                2.5
            } else {
                1.0
            };
            let points = Self::drop_points(camera, center, drop.velocity, modern, scale);
            if style.uses_original() && drop.kind == DropKind::Gush {
                let mut sprite = crate::render_effects::quad(
                    points.map(|p| p.to_array()),
                    [[1.0; 3]; 4],
                    Some(image),
                    0,
                );
                for v in &mut sprite {
                    v.flags = render_mesh::TEXTURED
                        | render_mesh::ALPHA
                        | render_mesh::FOG
                        | render_mesh::DOUBLE_SIDED
                        | render_mesh::STAIN
                        | if style == BloodStyle::OriginalHd {
                            render_mesh::BLOOD_HD
                        } else {
                            0
                        };
                    v.opacity = 0.9;
                }
                vertices.extend(sprite);
                continue;
            }
            vertices.extend([0, 1, 2, 1, 3, 2].map(|i| Vertex {
                position: points[i].to_array(),
                color: if modern {
                    [0.38, 0.008, 0.016]
                } else {
                    [127.0 / 255.0, 16.0 / 255.0, 23.0 / 255.0]
                },
                uv: [
                    if i & 1 == 0 { -1.0 } else { 1.0 },
                    if i & 2 == 0 { -1.0 } else { 1.0 },
                ],
                opacity: 0.9,
                flags: render_mesh::ALPHA
                    | render_mesh::FOG
                    | render_mesh::DOUBLE_SIDED
                    | if modern { render_mesh::SOFT } else { 0 }
                    | if style == BloodStyle::OriginalHd {
                        render_mesh::STAIN | render_mesh::BLOOD_HD
                    } else {
                        0
                    },
                ..Vertex::zeroed()
            }));
        }
    }

    pub(crate) fn drop_points(
        camera: Mat3,
        center: Vec3,
        velocity: Vec3,
        modern: bool,
        scale: f32,
    ) -> [Vec3; 4] {
        let projected = velocity - camera.z_axis * velocity.dot(camera.z_axis);
        let along = if modern {
            projected.try_normalize().unwrap_or(camera.y_axis)
        } else {
            camera.y_axis
        };
        let right = along.cross(camera.z_axis) * if modern { 7.0 } else { 11.0 } * scale;
        let up = along
            * if modern {
                (9.0 + projected.length().min(150.0) * 0.12) * scale
            } else {
                11.0 * scale
            };
        [
            center - right - up,
            center + right - up,
            center - right + up,
            center + right + up,
        ]
    }

    pub(crate) fn has_drops(&self) -> bool {
        !self.drops.is_empty()
    }
}
