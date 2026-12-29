use crate::{
    cutscene::Light,
    math::wrap,
    motion::{Model, transform},
};
use glam::Vec3;
use tenchu_assets::{
    Result,
    kurenai::{Start, cutscene::PropDefinition},
};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Prop {
    pub definition: PropDefinition,
    pub placement: Placement,
    pub visible: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub enum Placement {
    Bone(usize),
    Fixed(Start),
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Lantern {
    pub light: Light,
    bone: usize,
    offset: Vec3,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Props {
    pub attached: [Option<Prop>; 2],
    pub fixed: [Option<Prop>; 16],
    pub lantern: Option<Lantern>,
}

pub(super) fn point(w: &[u32]) -> Start {
    Start {
        position: [w[0], w[1], w[2]].map(f32::from_bits),
        yaw: wrap(f32::from_bits(w[3])),
    }
}

impl Props {
    pub(super) fn command(
        &mut self,
        definitions: &[PropDefinition],
        op: u8,
        arg: u32,
        w: &[u32],
    ) -> Result<()> {
        let index = arg as u16 as usize;
        let attachment = (arg >> 16) as usize;
        let definition = || {
            definitions
                .get(index)
                .copied()
                .ok_or_else(|| format!("Missing Kurenai scene prop {index}"))
        };
        match op {
            0x17 => {
                let slot = usize::from(self.attached[0].is_some());
                self.attached[slot] = Some(Prop {
                    definition: definition()?,
                    placement: Placement::Bone(attachment),
                    visible: false,
                });
            }
            0x19 => {
                for prop in self.attached.iter_mut().flatten() {
                    prop.visible = true;
                }
            }
            0x18 => {
                // Both tasks retire. The EE clears slot zero twice, leaving
                // a stale handle in slot one which cannot display a live prop.
                self.attached = [None, None];
            }
            0x45 => {
                *self
                    .fixed
                    .get_mut(attachment)
                    .ok_or("Invalid Kurenai scene prop slot")? = Some(Prop {
                    definition: definition()?,
                    placement: Placement::Fixed(point(w)),
                    visible: false,
                });
            }
            0x46 | 0x47 => {
                let slot = self
                    .fixed
                    .get_mut(index)
                    .ok_or("Invalid Kurenai scene prop slot")?;
                if op == 0x47 {
                    *slot = None;
                } else if let Some(prop) = slot {
                    prop.visible = true;
                }
            }
            0x75 => {
                let mut light = Light::new(arg as u8 as u16, 0, w);
                light.enabled = false;
                self.lantern = Some(Lantern {
                    offset: light.position,
                    bone: (arg >> 8) as u8 as usize,
                    light,
                });
            }
            0x76 => {
                if let Some(lantern) = &mut self.lantern {
                    lantern.light.enabled = true;
                }
            }
            0x77 => self.lantern = None,
            _ => return Err(format!("Unsupported Kurenai prop command {op:#x}")),
        }
        Ok(())
    }

    pub(super) fn update(&mut self, model: &Model, status: u32) {
        if status & 0x19 != 1 {
            *self = Self::default();
        } else if let Some(lantern) = &mut self.lantern
            && lantern.light.enabled
        {
            lantern.light.position =
                transform(model.bone(lantern.bone), lantern.offset.extend(1.)).truncate();
        }
    }
}
