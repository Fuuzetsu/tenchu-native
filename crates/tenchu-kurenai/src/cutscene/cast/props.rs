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

#[derive(PartialEq, serde::Serialize, serde::Deserialize)]
enum Slot {
    Attached(usize),
    Fixed(usize),
    Unbound,
}

impl Slot {
    fn fixed(index: usize) -> Result<Self> {
        (index < 16)
            .then_some(Self::Fixed(index))
            .ok_or_else(|| "Invalid Kurenai scene prop slot".into())
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Props {
    tasks: Vec<(Slot, Prop)>,
    pub lantern: Option<Lantern>,
}

pub(super) fn point(w: &[u32]) -> Start {
    Start {
        position: [w[0], w[1], w[2]].map(f32::from_bits),
        yaw: wrap(f32::from_bits(w[3])),
    }
}

impl Props {
    /// The most recently created task runs first at priority 9400.
    pub fn models(&self) -> impl Iterator<Item = &Prop> {
        self.tasks.iter().rev().map(|(_, prop)| prop)
    }

    fn create(&mut self, slot: Slot, definition: PropDefinition, placement: Placement) {
        // Opcode 0x45 replaces the handle, without retiring the old task.
        // In episodes 7 and 8 the first pair outlives the second pair.
        if let Some((previous, _)) = self.tasks.iter_mut().find(|(s, _)| *s == slot) {
            *previous = Slot::Unbound;
        }
        self.tasks.push((
            slot,
            Prop {
                definition,
                placement,
                visible: false,
            },
        ));
    }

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
                let second = self.tasks.iter().any(|(s, _)| *s == Slot::Attached(0));
                self.create(
                    Slot::Attached(usize::from(second)),
                    definition()?,
                    Placement::Bone(attachment),
                );
            }
            0x19 => {
                for (slot, prop) in &mut self.tasks {
                    if matches!(slot, Slot::Attached(_)) {
                        prop.visible = true;
                    }
                }
            }
            0x18 => {
                // Both tasks retire. The EE clears slot zero twice, leaving
                // a stale handle in slot one which cannot display a live prop.
                self.tasks.retain(|(s, _)| !matches!(s, Slot::Attached(_)));
            }
            0x45 => self.create(
                Slot::fixed(attachment)?,
                definition()?,
                Placement::Fixed(point(w)),
            ),
            0x46 | 0x47 => {
                let slot = Slot::fixed(index)?;
                if op == 0x47 {
                    self.tasks.retain(|(s, _)| *s != slot);
                } else if let Some((_, prop)) = self.tasks.iter_mut().find(|(s, _)| *s == slot) {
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
