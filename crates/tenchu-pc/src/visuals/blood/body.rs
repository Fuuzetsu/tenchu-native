use super::*;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct PartPose {
    pub rotation: Mat3,
    pub translation: Vec3,
}

impl From<Matrix> for PartPose {
    fn from(matrix: Matrix) -> Self {
        Self {
            rotation: rotation(matrix),
            translation: translation(matrix),
        }
    }
}

pub(crate) struct BodyPart<V = Vec<Vertex>> {
    pub key: Part,
    pub pose: PartPose,
    pub vertices: V,
}

pub(crate) struct Attachment<'a> {
    pub pose: PartPose,
    pub deformation: Option<super::super::motion::Deformation<'a>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Mark {
    pub(crate) fn body_patches(&self) -> impl Iterator<Item = (Part, &[Vertex])> {
        self.0
            .iter()
            .filter_map(|patch| Some((patch.part?, patch.vertices.as_slice())))
    }
}

impl Blood {
    pub(crate) fn clear_model_stains(&mut self) {
        self.marks.retain_attached(|mark| mark.1 != Kind::Body);
    }

    pub(crate) fn invalidate_models(&mut self) {
        self.clear_model_stains();
        self.marks
            .retain_attached(|mark| mark.0.iter().all(|patch| patch.part.is_none()));
        self.sprays.clear();
        self.runoff.clear();
        self.wounds.clear();
        self.weapons.clear();
        self.gushes.values_mut().for_each(|g| *g = Gush::Finished);
    }

    pub(crate) fn wound_body(
        &mut self,
        parts: &[BodyPart<impl AsRef<[Vertex]>>],
        position: Vec3,
        approach: Option<Vec3>,
        settings: &settings::Blood,
        curved: bool,
    ) -> Option<(Part, Vec3)> {
        let contact = approach.and_then(|direction| {
            parts
                .iter()
                .enumerate()
                .flat_map(|(index, BodyPart { vertices, .. })| {
                    vertices.as_ref().chunks_exact(3).filter_map(move |t| {
                        surfaces::intersect(
                            &[t[0], t[1], t[2]],
                            position + direction * 2000.0,
                            position - direction * 600.0,
                        )
                        .map(|hit| (index, hit))
                    })
                })
                .min_by(|a, b| a.1.fraction.total_cmp(&b.1.fraction))
                .map(|(index, hit)| (index, hit.position, hit.normal))
        });
        let nearest = contact.or_else(|| {
            parts
                .iter()
                .enumerate()
                .flat_map(|(i, BodyPart { vertices, .. })| {
                    vertices.as_ref().chunks_exact(3).map(move |t| {
                        let triangle = [t[0], t[1], t[2]];
                        let point = surfaces::closest(&triangle, position);
                        let [a, b, c] = triangle.map(|v| Vec3::from(v.position));
                        (i, point, (b - a).cross(c - a).normalize_or_zero())
                    })
                })
                .min_by(|a, b| {
                    a.1.distance_squared(position)
                        .total_cmp(&b.1.distance_squared(position))
                })
        });
        let (index, center, normal) = nearest?;
        if center.distance_squared(position) > 1200.0_f32.powi(2) {
            return None;
        }
        self.random();
        let radius = 120.0 + f32::from(settings.amount.min(200)) * 0.8;
        let stamp = Stamp {
            center,
            normal,
            radius,
            depth: if curved { radius } else { 32.0 },
            seed: self.seed,
            shape: None,
        };
        if settings.model_stains {
            self.stain_body(parts, stamp, settings.mark_limit(), curved);
        }
        let BodyPart { key, pose, .. } = &parts[index];
        let r = pose.rotation;
        if r.determinant().abs() < 0.0001 {
            return None;
        }
        let position = r.inverse() * (center - pose.translation);
        if settings.drips != BloodStyle::Off && settings.seconds != 0 {
            self.start_wound(*key, position, r.transpose() * normal);
        }
        Some((*key, position))
    }

    pub(crate) fn start_wound(&mut self, part: Part, position: Vec3, normal: Vec3) {
        self.wounds.push_back(Wound {
            part,
            position,
            normal,
            age: 0,
        });
        while self.wounds.len() > WOUND_LIMIT {
            self.wounds.pop_front();
        }
    }

    fn stain_body(
        &mut self,
        parts: &[BodyPart<impl AsRef<[Vertex]>>],
        stamp: Stamp,
        limit: usize,
        curved: bool,
    ) {
        let projection = stamp.prepare();
        let mut patches = Vec::new();
        for &BodyPart {
            key,
            pose,
            ref vertices,
        } in parts
        {
            let r = pose.rotation;
            if r.determinant().abs() < 0.0001 {
                continue;
            }
            let inverse = r.inverse();
            let offset = pose.translation;
            let mut projected = Vec::new();
            for triangle in vertices.as_ref().chunks_exact(3) {
                let face = &[triangle[0], triangle[1], triangle[2]];
                if curved {
                    projection.project_body(face, &mut projected);
                } else {
                    projection.project(face, &mut projected);
                }
            }
            for v in &mut projected {
                v.position = (inverse * (Vec3::from(v.position) - offset)).to_array();
                v.normal = (r.transpose() * Vec3::from(v.normal)).to_array();
            }
            if !projected.is_empty() {
                patches.push(Patch {
                    part: Some(key),
                    vertices: projected,
                    sources: Vec::new(),
                    bounds: Default::default(),
                });
            }
        }
        self.retain(Mark(patches, Kind::Body), limit);
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn attached_parts(&self) -> impl Iterator<Item = Part> + '_ {
        self.marks
            .attached
            .iter()
            .flat_map(|(_, mark)| mark.0.iter().filter_map(|p| p.part))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn body_marks(&self) -> impl Iterator<Item = &Arc<Mark>> {
        self.marks
            .attached
            .iter()
            .filter_map(|(_, mark)| (mark.1 == Kind::Body).then_some(mark))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn retain_body_marks(&mut self, mut keep: impl FnMut(&Mark) -> bool) {
        self.marks
            .retain_attached(|mark| mark.1 != Kind::Body || keep(mark));
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn retain_attached_parts(&mut self, mut exists: impl FnMut(Part) -> bool) {
        self.marks
            .retain_attached(|mark| mark.0.iter().all(|p| p.part.is_none_or(&mut exists)));
    }

    pub(crate) fn append_attached<'a>(
        &self,
        view: &View,
        mut transform: impl FnMut(Part) -> Option<Attachment<'a>>,
        vertices: &mut Vec<Vertex>,
    ) {
        let frustum = view.projection.map(crate::renderer::Frustum::new);
        for (_, mark) in &self.marks.attached {
            let opacity = mark.1.opacity(self.tick.unwrap_or_default());
            for patch in &mark.0 {
                let attachment = if let Some(key) = patch.part {
                    let Some(attachment) = transform(key) else {
                        continue;
                    };
                    attachment
                } else {
                    Attachment {
                        pose: Matrix::default().into(),
                        deformation: None,
                    }
                };
                let rotation = attachment.pose.rotation;
                let offset = attachment.pose.translation;
                if rotation.determinant().abs() < 0.0001 {
                    continue;
                }
                let deformation = attachment.deformation;
                if frustum.as_ref().is_some_and(|frustum| {
                    !patch.visible(frustum, rotation, offset, deformation.as_ref(), view.wind)
                }) {
                    continue;
                }
                let normal = rotation.inverse().transpose();
                vertices.extend(patch.vertices.iter().map(|v| {
                    let mut vertex = Vertex {
                        position: (rotation * Vec3::from(v.position) + offset).to_array(),
                        normal: (normal * Vec3::from(v.normal)).to_array(),
                        opacity: v.opacity * opacity,
                        ..*v
                    };
                    if let Some(deformation) = &deformation {
                        deformation.vertex(&mut vertex);
                    }
                    vertex
                }));
            }
        }
    }
}
