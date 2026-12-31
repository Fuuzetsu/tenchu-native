//! Optional SLUS-21129 English subtitles for the Japanese-voice track.
//! Only the caption events cross into Kurenai. The US cut, camera, audio
//! and actor commands never drive the Japanese game.
use super::{Payload, Scene};
use crate::{ReadAt, Result, disc::Disc, u32_le};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Serialize, Deserialize)]
pub struct Captions(Vec<Vec<Vec<Change>>>);

#[derive(Serialize, Deserialize)]
struct Change {
    cut: u16,
    frame: u16,
    rows: [String; 2],
}

fn checked(disc: &Disc<impl ReadAt>, name: &str, size: u32, sha: &str) -> Result<Vec<u8>> {
    let entry = disc.find(name)?;
    if entry.size == size {
        let bytes = disc.file(&entry).read(0, size as usize)?;
        if format!("{:x}", Sha256::digest(&bytes)) == sha {
            return Ok(bytes);
        }
    }
    Err(format!("Unexpected {name} on Fatal Shadows (USA)"))
}

fn records<'a>(data: &'a [u8], magic: &[u8; 4]) -> Vec<&'a [u8]> {
    let mut starts: Vec<_> = (0..data.len())
        .step_by(2048)
        .filter(|&i| data[i..].starts_with(magic))
        .collect();
    starts.push(data.len());
    starts.windows(2).map(|w| &data[w[0]..w[1]]).collect()
}

fn line(group: &[u8], index: usize) -> Result<String> {
    if index >= u32_le(group, 0)? as usize {
        return Err("Invalid Fatal Shadows caption slot".into());
    }
    let start = u32_le(group, 4 + index * 4)? as usize;
    let bytes = group
        .get(start..)
        .ok_or("Invalid Fatal Shadows text offset")?;
    let end = bytes
        .iter()
        .position(|&b| b == 0)
        .ok_or("Unterminated Fatal Shadows text")?;
    Ok(encoding_rs::WINDOWS_1252
        .decode(&bytes[..end])
        .0
        .trim()
        .to_owned())
}

fn timeline(data: &[u8], id: usize, group: &[u8]) -> Result<Vec<Change>> {
    let cuts = Scene::read_cuts(data, id as i16, true)?;
    let mut changes = Vec::new();
    let mut rows = [String::new(), String::new()];
    for (cut, block) in cuts.iter().enumerate() {
        for cmd in &block.tracks[0] {
            match cmd.opcode() {
                6 => rows = Default::default(),
                0x74 => {
                    let Payload::Words(coords) = &cmd.payload else {
                        return Err("Missing Fatal Shadows subtitle coordinates".into());
                    };
                    let row = match coords[0] as u16 {
                        184 => 0,
                        200 => 1,
                        _ => return Err("Invalid Fatal Shadows subtitle row".into()),
                    };
                    let text = line(group, cmd.argument() as u16 as usize)?;
                    // Empty placeholders can follow a line that is still on screen.
                    if text.is_empty() {
                        continue;
                    }
                    rows[row] = text;
                }
                _ => continue,
            }
            changes.push(Change {
                cut: cut as u16,
                frame: cmd.frame,
                rows: rows.clone(),
            });
        }
    }
    Ok(changes)
}

impl Captions {
    pub fn import(disc: &Disc<impl ReadAt>) -> Result<Self> {
        disc.find("SLUS_211.29")
            .map_err(|_| "Choose Tenchu Fatal Shadows (USA), SLUS-21129")?;
        let text = checked(
            disc,
            "CSLBIN/T01TD.TCD",
            47104,
            "bd43456b0c582d546caa550a55b56c2eb94f82659a3208bfca9b8ffdd986dbe8",
        )?;
        // C01SNE uses the dub's different timings. C00SNE follows the Japanese voices.
        let script = checked(
            disc,
            "CSLBIN/C00SNE.BIN",
            58054656,
            "d8003bdd6c48700c90c9a5307d42e997d031d0f7b39589c95be5f5420f7cb341",
        )?;
        let titles = records(&text, b"TCDt");
        let scenes = records(&script, b"EVDv");
        if titles.len() != 18 || scenes.len() != 68 {
            return Err("Unexpected Fatal Shadows scene directory".into());
        }
        // Two regional intro records precede the story. The six uncaptioned
        // episode 15 variants occur before its three numbered TCD groups.
        let mut next = 2;
        let mut episodes = Vec::new();
        for (episode, tcd) in titles.into_iter().enumerate() {
            if episode == 15 {
                next += 6;
            }
            let mut groups = Vec::new();
            for id in 0..u32_le(tcd, 4)? as usize {
                let at = u32_le(tcd, 16 + id * 4)? as usize;
                let group = tcd.get(at..).ok_or("Invalid Fatal Shadows caption group")?;
                groups.push(timeline(scenes[next], id, group)?);
                next += 1;
            }
            episodes.push(groups);
        }
        Ok(Self(episodes))
    }

    /// A known scene can have no visible lines, including while the Japanese
    /// disc is showing a caption. Only a missing scene requests a fallback.
    pub fn rows(&self, episode: i16, scene: i16, cut: usize, frame: i32) -> Option<&[String]> {
        let changes = self.0.get(episode as usize)?.get(scene as usize)?;
        let end =
            changes.partition_point(|c| (usize::from(c.cut), i32::from(c.frame)) <= (cut, frame));
        Some(changes[..end].last().map_or(&[], |c| &c.rows[..]))
    }
}
