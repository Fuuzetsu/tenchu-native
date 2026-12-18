use super::*;

impl Cloth {
    pub(super) fn shade(&mut self, ambient: Vec3, lights: [([f32; 4], [f32; 4]); 2]) -> Result<()> {
        for i in 0..self.len()? {
            let normal = Vec3::from(self.points[i].normal);
            let mut total = Vec3::ZERO;
            for (color, position) in lights {
                let ray = self.position(i) - Vec3::from_slice(&position);
                let mut distance = ray.length();
                let mut dot = (ray * distance.recip()).dot(normal);
                if dot < 0. {
                    dot = 0.;
                }
                let mut contribution = Vec3::from_slice(&color) * dot;
                let radius = position[3];
                if distance > radius {
                    distance = radius;
                }
                let attenuation = (radius - distance) / radius;
                contribution *= attenuation * attenuation;
                let scale = contribution.max_element();
                if scale > 1. {
                    contribution *= scale.recip();
                }
                total += contribution;
            }
            let [r, g, b] = (total + ambient)
                .to_array()
                .map(|v| (v.clamp(0., 1.) * 255.) as u8);
            self.mesh[i].color = u32::from_le_bytes([b, g, r, 255]);
        }
        Ok(())
    }

    pub(super) fn flip(&mut self) -> Result<()> {
        let n = self.len()?;
        for p in &mut self.points[..n] {
            p.normal = p.normal.map(|v| -v);
        }
        Ok(())
    }
}
