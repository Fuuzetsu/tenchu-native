//! A weapon keeps its identity while hidden. The two hands can use the
//! same mesh with different attachment transforms.
use crate::{Draw, host::Memory};
use glam::Mat4;
use tenchu_assets::Result;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Weapon {
    pub actor: usize,
    pub player: Option<usize>,
    pub attachment: usize,
    pub kind: u16,
    pub transform: Mat4,
    pub swinging: bool,
    pub bleeding: bool,
}

impl<S: tenchu_assets::ReadAt> crate::Game<S> {
    /// Weapon meshes separate the blade faces into the shared metal texture.
    pub fn blade_material(&self, draw: &Draw) -> bool {
        self.host
            .graphics
            .textures
            .get(&draw.device.textures[0])
            .and_then(|texture| texture.name.as_deref())
            .is_some_and(|name| name.eq_ignore_ascii_case("weap01.dds"))
    }
}

impl Weapon {
    pub(super) fn collect(
        out: &mut Vec<Self>,
        ram: &Memory<'_>,
        actor: u32,
        player: Option<usize>,
    ) -> Result<()> {
        if actor == 0 {
            return Ok(());
        }
        let mut attachment = ram.read::<u32>(actor + 0x36c)?;
        if attachment == 0 {
            return Ok(());
        }
        let flags = ram.read::<u32>(actor + 0x31c)?;
        let render = ram.read::<u32>(actor + 160 + 212)?;
        for _ in 0..2 {
            let kind = ram.read::<u16>(attachment + 0xa4)?;
            let model = attachment + 0xa8;
            if ram.read::<u32>(attachment + 0x240)? != actor {
                break;
            }
            if !matches!(kind, 0 | 3 | 14 | 24) && ram.read::<u32>(model + 384)? != 0 {
                out.push(Self {
                    player,
                    actor: actor as usize,
                    attachment: attachment as usize,
                    kind,
                    transform: Mat4::from_cols_array_2d(&ram.read(model + 288)?),
                    swinging: flags & 0x1000 != 0 || render & 0x600000 != 0,
                    bleeding: render & 0x2000000 != 0,
                });
            }
            attachment = ram.read(attachment + 0x250)?;
            if attachment == 0 {
                break;
            }
        }
        Ok(())
    }

    /// Legacy mesh draws use an exact change of basis on the model matrix.
    pub fn submitted(&self, draw: &Draw) -> bool {
        if draw.layer == crate::EffectLayer::OriginalBody
            || !matches!(draw.device.shader, 0x1006..=0x1008)
            || draw.device.target != 0
            || draw.primitive != 5
        {
            return false;
        }
        let world = crate::model::flip_y(self.transform.to_cols_array_2d());
        world == draw.device.transforms[6]
    }
}
