mod focus;
use super::Result;
use glam::Vec3;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Screen {
    pub layers: [Layer; 2],
    shifts: Vec<focus::Shift>,
    pub blur: Option<u8>,
    pub effects: u8,
    pub negate: bool,
    pub background: u16,
    pub stage_fog: bool,
    #[serde(skip)]
    pub(crate) clear_margins: bool,
    pub ambient: Option<Vec3>,
    pub lights: Vec<Light>,
    pub extra: Vec<Light>,
    pub curtains: [Option<Curtain>; 2],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Layer {
    pub active: bool,
    pub mode: u8,
    pub position: Vec3,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Light {
    pub slot: u16,
    pub kind: u16,
    pub position: Vec3,
    pub color: Vec3,
    pub radius: f32,
    pub enabled: bool,
}

fn vector(w: &[u32]) -> Vec3 {
    Vec3::from([w[0], w[1], w[2]].map(f32::from_bits))
}

impl Light {
    pub(super) fn new(slot: u16, kind: u16, words: &[u32]) -> Self {
        Self {
            slot,
            kind,
            position: vector(words),
            color: vector(&words[3..]),
            radius: f32::from_bits(words[6]),
            enabled: true,
        }
    }
}

impl Screen {
    pub(super) fn command(&mut self, cut: usize, op: u8, arg: u32, w: &[u32]) -> Result<()> {
        let slot = arg as u16;
        match op {
            7 | 8 => {
                self.extra.retain(|l| l.slot != slot);
                if op == 7 {
                    self.extra.push(Light::new(slot, 0, w));
                }
            }
            9 => {
                self.blur = Some(slot as u8);
                self.effects = (arg >> 16) as u8 & 7;
            }
            0x52 => {
                self.stage_fog = true;
                self.clear_margins = false;
                self.blur = None;
            }
            0x60 => self.negate = slot != 0,
            0x53 => self.clear_margins = true,
            0x55 => self.ambient = Some(vector(w)),
            0x65 => {
                self.lights.clear();
                for row in w.chunks_exact(8) {
                    let mut light =
                        Light::new((row[0] >> 16) as u8 as u16, row[0] as u16, &row[1..]);
                    light.enabled = row[0] >> 24 != 0;
                    self.lights.push(light);
                }
            }
            0x80..=0x82 => {
                let curtain = self
                    .curtains
                    .get_mut(arg as usize)
                    .ok_or("Invalid Kurenai curtain")?;
                if op == 0x80 {
                    *curtain = Some(Curtain::new(cut, w));
                } else {
                    let c = curtain.as_mut().ok_or("Missing Kurenai curtain")?;
                    if op == 0x81 {
                        match w[0] {
                            0 => c.flags |= 0x2000000,
                            1 => c.flags &= !0x2000000,
                            2 => c.flags |= 0x80000000,
                            _ => (),
                        }
                    } else {
                        c.flags = (c.flags & 0xf7ffe0ff) | w[2] | 0x8000000;
                        c.duration = w[1] as i32;
                        c.target = w[0] as i32;
                    }
                }
            }
            0x84 => self.shifts.push(focus::Shift::new(arg, w)),
            0x83 | 0x85 | 0x86 => {
                let layer = &mut self.layers[usize::from(arg & 0x8000 == 0)];
                if op == 0x83 {
                    layer.mode = arg as u8;
                    layer.position = vector(w);
                } else {
                    layer.active = op == 0x86;
                }
            }
            0x8a => self.background = slot,
            _ => return Err(format!("Unsupported Kurenai scene command {op:#x}")),
        }
        Ok(())
    }

    pub fn tick_layers(&mut self, cut: usize, status: u32) {
        self.shifts
            .retain_mut(|task| status & 0x19 == 1 && task.tick(&mut self.layers));
        for entry in &mut self.curtains {
            if let Some(c) = entry {
                if status & 0x19 != 1
                    || c.flags & 0x80000000 != 0
                    || (c.flags & 0x1000000 != 0 && cut != c.cut)
                {
                    *entry = None;
                } else {
                    c.tick();
                }
            }
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Curtain {
    /// Left, top, right, bottom in the original 512 by 224 viewport.
    pub edges: [i32; 4],
    cut: usize,
    flags: u32,
    start: [i32; 4],
    target: i32,
    duration: i32,
    frame: i32,
}

impl Curtain {
    fn new(cut: usize, w: &[u32]) -> Self {
        Self {
            edges: [
                (w[0] >> 16) as i32,
                (w[1] >> 17) as i32,
                w[0] as u16 as i32,
                (w[1] as u16 >> 1) as i32,
            ],
            cut,
            flags: w[2],
            start: [0; 4],
            target: 0,
            duration: 0,
            frame: 0,
        }
    }

    pub fn visible(&self) -> bool {
        self.flags & 0x2000000 != 0
            && self.edges[2] > 0
            && self.edges[0] < 512
            && self.edges[3] > 0
            && self.edges[1] < 224
    }

    fn tick(&mut self) {
        if self.flags & 0x8000000 == 0 {
            return;
        }
        if self.frame == 0 {
            self.start = self.edges;
        }
        let sine = self.flags & 0x1000 != 0;
        let displacement = if sine {
            let step = std::f32::consts::FRAC_PI_2 / self.duration as f32;
            (self.target as f32 * crate::math::trig::sin(step * self.frame as f32)) as i32 as f32
        } else {
            self.target as f32 / self.duration as f32 * (self.frame + 1) as f32
        };
        let axis = usize::from(self.flags & 0x300 == 0);
        for edge in [axis, axis + 2] {
            let coord = self.start[edge] as f32;
            self.edges[edge] = if self.flags & 0x100 == 0 && self.flags & 0x600 != 0 {
                coord - displacement
            } else {
                coord + displacement
            } as i32;
        }
        self.frame += 1;
        if self.frame >= self.duration + i32::from(sine) {
            self.flags &= !0x8001000;
            self.frame = 0;
        }
    }
}
