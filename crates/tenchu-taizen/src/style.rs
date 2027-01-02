//! Read only the requested KMTv tracks without binding a second actor.
//! Archive and channel offsets follow render/motion_bank.c and
//! render/joint_stream.c from tenchu-taizen-decomp.
use crate::{Game, data, retail::field};
use std::collections::BTreeMap;
use tenchu_assets::{
    Result,
    kurenai::{
        motion::{
            BONES, Clip, Rig,
            style::{ACTIONS, Fighter},
        },
        sequence::Sequence,
    },
};

fn half(data: &[u8], at: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        data.get(at..at + 2)
            .ok_or("Truncated PSP motion")?
            .try_into()
            .unwrap(),
    ))
}
fn word(data: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        data.get(at..at + 4)
            .ok_or("Truncated PSP motion table")?
            .try_into()
            .unwrap(),
    ))
}
fn row<'a>(data: &'a [u8], magic: &[u8; 4], index: u16) -> Result<Option<&'a [u8]>> {
    if !data.starts_with(magic) || index < 2 || u32::from(index - 2) >= word(data, 4)? {
        return Err("Invalid PSP animation index".into());
    }
    let start = word(data, usize::from(index) * 4)?;
    if start == u32::MAX {
        return Ok(None);
    }
    Ok(Some(
        data.get(start as usize..).ok_or("Bad animation offset")?,
    ))
}
fn clip(mt: &[u8], seq: &[u8], index: u16) -> Result<Clip> {
    let m = row(mt, b"TgMT", index)?
        .filter(|v| v.starts_with(b"KMTv"))
        .ok_or("Missing PSP clip")?;
    let end = half(m, field::MotionClip_frameFlags as usize)? & 0x7ffe;
    let mut frames = vec![[[0; 4]; BONES]; usize::from(end / 2) + 1];
    for joint in 0..BONES {
        for axis in 0..4 {
            let channel = word(
                m,
                field::MotionClip_channels as usize + 16 * joint + axis * 4,
            )?;
            for (i, frame) in frames.iter_mut().enumerate() {
                frame[joint][axis] = if channel & 0x80000000 != 0 {
                    channel as i16
                } else {
                    half(m, channel as usize + i * 2)? as i16
                };
            }
        }
    }
    let sequence = if seq.is_empty() {
        None
    } else {
        row(seq, b"KSTv", index)?.map(Sequence::parse).transpose()?
    };
    Ok(Clip {
        end,
        frames,
        sequence,
    })
}

impl Game {
    fn animation_file(&self, bank: u16, offset: i32) -> Result<Vec<u8>> {
        let record = data::modelFiles + i32::from(bank) * 24 + offset;
        let length = self.u32(record + 4) as usize;
        if length > 8 * 1024 * 1024 {
            return Err("Invalid motion archive length".into());
        }
        let mut bytes = vec![0; length];
        if length != 0 {
            self.assets.read(
                self.language,
                "ARC/NCHARA.BIN",
                u64::from(self.u32(record)),
                &mut bytes,
            )?;
        }
        Ok(bytes)
    }

    pub fn fighter(&self, id: u8) -> Result<Fighter> {
        let record = self.load_costume(id, 2)?;
        let set = self.i32(record + field::ModelResource_sets);
        let rig = Rig {
            parts: 0,
            parents: std::array::from_fn(|i| {
                let p = self
                    .i16(set + field::JointMatrices_links + i as i32 * 4 + field::JointLink_parent);
                (p >= 0 && (p as usize) < BONES).then_some(p as usize)
            }),
            translations: std::array::from_fn(|i| {
                self.vec3(set + field::JointMatrices_offsets + i as i32 * 12)
                    .to_array()
            }),
            bind: std::array::from_fn(|i| {
                self.matrix(set + field::JointMatrices_joints + i as i32 * 64)
                    .to_cols_array()
            }),
        };
        let profile = self.i32(data::actorProfiles + i32::from(id) * 4);
        let table = self.i32(profile + field::ActorProfile_motions);
        let mut clips = BTreeMap::new();
        let mut archives = BTreeMap::new();
        for action in ACTIONS {
            let entry = table + i32::from(action) * 6;
            let index = self.u16(entry + field::ActorMotion_clipIndex);
            if index == u16::MAX || index < 2 {
                continue;
            }
            let bank = self.u16(entry + field::ActorMotion_bankIndex);
            if let std::collections::btree_map::Entry::Vacant(slot) = archives.entry(bank) {
                slot.insert((
                    self.animation_file(bank, 8)?,
                    self.animation_file(bank, 16)?,
                ));
            }
            let (mt, seq) = &archives[&bank];
            clips.insert(
                action,
                clip(mt, seq, index).map_err(|e| format!("Taizen {id} action {action}: {e}"))?,
            );
        }
        // The first three entries of the profile-specific ComboStep tables
        // are the straight chain. Several profiles use a special action instead.
        let steps = [
            data::actor00Steps,
            data::actor01Steps,
            data::actor02Steps,
            data::actor03Steps,
            data::actor04Steps,
            data::actor05Steps,
            data::actor06Steps,
            data::actor07Steps,
            data::actor08Steps,
            data::actor09Steps,
            data::actor10Steps,
            data::actor11Steps,
            data::actor12Steps,
            data::actor13Steps,
            data::actor14Steps,
            data::actor15Steps,
            data::actor16Steps,
            data::actor17Steps,
            data::actor18Steps,
            data::actor19Steps,
            data::actor20Steps,
            data::actor21Steps,
            data::actor22Steps,
            data::actor23Steps,
            data::actor24Steps,
            data::actor25Steps,
            0,
            data::actor27Steps,
            data::actor28Steps,
            data::actor29Steps,
            0,
            0,
            data::actor32Steps,
        ][usize::from(id)];
        let mut combo = BTreeMap::new();
        for i in 0..2 {
            let step = steps + i * 8;
            if steps == 0 || self.i16(step + field::ComboStep_motion) != 84 + i as i16 {
                break;
            }
            let start = self.i16(step + field::ComboStep_chainFrame);
            let end = self.i16(step + field::ComboStep_closeFrame);
            if end >= start {
                combo.insert(84 + i as u16, [start, end]);
            }
        }
        Ok(Fighter {
            rig,
            clips,
            combo,
            weapon: self.u16(profile + field::ActorProfile_weaponId),
            run: self.f32(profile + field::ActorProfile_runSpeed),
            walk: self.f32(profile + field::ActorProfile_walkSpeed),
            turn: self.f32(profile + field::ActorProfile_turnLimit),
        })
    }
}

pub(crate) struct Moveset {
    profile: i32,
    clips: BTreeMap<u16, Clip>,
}

impl Game {
    pub fn set_moveset(&mut self, player: u8, clips: BTreeMap<u16, Clip>) -> Result<()> {
        if player >= 33 {
            return Err("Invalid player profile".into());
        }
        self.moveset = (!clips.is_empty()).then(|| Moveset {
            profile: self.i32(data::actorProfiles + i32::from(player) * 4),
            clips,
        });
        Ok(())
    }

    pub(crate) fn player_clip(&self, model: i32, clip: i32) -> Option<&Clip> {
        let style = self.moveset.as_ref()?;
        // The gallery controls slot zero on both consoles. primaryPlayer
        // points to a different actor on the second console.
        let player = self.i32(data::players);
        if player == 0
            || model != player + field::Actor_model
            || self.i32(player + field::Actor_profile) != style.profile
        {
            return None;
        }
        let motions = self.i32(style.profile + field::ActorProfile_motions);
        if self.i32(player + field::Actor_motions) != motions {
            return None;
        }
        // A blend can sample the incoming clip before Actor_motion changes.
        let matches = |action: u16| {
            let entry = motions + i32::from(action) * 6;
            let archive =
                self.getModelData(i32::from(self.u16(entry + field::ActorMotion_bankIndex)));
            archive != 0
                && self.archiveClip(
                    archive,
                    i32::from(self.u16(entry + field::ActorMotion_clipIndex)),
                ) == clip
        };
        let current = self.i32(player + field::Actor_motion) as u16;
        if let Some(active) = style.clips.get(&current)
            && matches(current)
        {
            return Some(active);
        }
        style
            .clips
            .iter()
            .find_map(|(&id, c)| matches(id).then_some(c))
    }

    pub(crate) fn player_key(&self, clip: i32, frame: u16, track: i32) -> Option<[i16; 4]> {
        self.moveset.as_ref()?;
        let model = self.i32(self.i32(data::jointStream) + field::JointStream_model);
        let pose = self.player_clip(model, clip)?;
        pose.frames
            .get(usize::from(frame))?
            .get(track as usize)
            .copied()
    }

    pub(crate) fn player_power(&self, actor: i32, original: i16) -> i16 {
        if original > 0 && self.moveset.is_some() {
            let model = actor + field::Actor_model;
            if let Some(clip) = self.player_clip(model, self.i32(model + field::ActorModel_clip))
                && let Some((_, _, power, _)) = tenchu_assets::kurenai::motion::style::contact(clip)
            {
                return power;
            }
        }
        original
    }
}
