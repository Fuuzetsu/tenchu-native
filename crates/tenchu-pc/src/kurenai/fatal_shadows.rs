//! One-time import. Read only the English caption resources, then release
//! the source image. This disc is never a candidate for booting Kurenai.
use crate::{
    source,
    storage::{self, UserFile},
};
use chd::{Chd, read::ChdReader};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
    path::Path,
};
use tenchu_assets::{
    ReadAt, Result, check_span,
    disc::{Disc, SectorFormat},
    kurenai::cutscene::fatal_shadows::Captions,
};

struct ChdIso {
    reader: RefCell<ChdReader<BufReader<File>>>,
    stride: u64,
    len: u64,
}

impl ChdIso {
    fn open(path: &Path) -> Result<Self> {
        let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let chd = Chd::open(BufReader::new(file), None).map_err(|e| format!("CHD: {e}"))?;
        let stride = u64::from(chd.header().unit_bytes());
        // DVD and single-track MODE1 images both start with the 2048 data
        // bytes. CD CHDs pad each unit with the raw sector tail and subcode.
        if !matches!(stride, 2048 | 2448) {
            return Err("Expected a DVD or MODE1 Fatal Shadows CHD".into());
        }
        let len = chd.header().logical_bytes() / stride * 2048;
        Ok(Self {
            reader: RefCell::new(ChdReader::new(chd)),
            stride,
            len,
        })
    }
}

impl ReadAt for ChdIso {
    fn byte_len(&self) -> u64 {
        self.len
    }

    fn read_exact_at(&self, mut offset: u64, mut output: &mut [u8]) -> Result<()> {
        check_span(offset, output.len() as u64, self.len)?;
        let mut reader = self.reader.borrow_mut();
        while !output.is_empty() {
            let within = offset % 2048;
            let pos = (offset / 2048) * self.stride + within;
            let count = output.len().min((2048 - within) as usize);
            reader
                .seek(SeekFrom::Start(pos))
                .and_then(|_| reader.read_exact(&mut output[..count]))
                .map_err(|e| format!("Reading Fatal Shadows CHD: {e}"))?;
            output = &mut output[count..];
            offset += count as u64;
        }
        Ok(())
    }
}

pub(crate) fn read(path: &Path) -> Result<Captions> {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("chd"))
    {
        Captions::import(&Disc::open(ChdIso::open(path)?, SectorFormat::Iso, 0)?)
    } else {
        Captions::import(&source::open_disc(path)?)
    }
}

pub(crate) fn import(path: &Path) -> Result<Captions> {
    let captions = read(path)?;
    let bytes = postcard::to_allocvec(&captions).map_err(|e| e.to_string())?;
    storage::atomic_write(&UserFile::FatalShadowsSubtitles.path()?, &bytes)?;
    Ok(captions)
}

fn decode(bytes: &[u8]) -> Result<Captions> {
    // The verified pair of US resources always yields the same events.
    const ERROR: &str = "Reimport Fatal Shadows subtitles from the title screen";
    if format!("{:x}", Sha256::digest(bytes))
        != "a22c111ba436db1254c8be05e506aa3eee7c53ece0e97765311ec9c7ae91a640"
    {
        return Err(ERROR.into());
    }
    postcard::from_bytes(bytes).map_err(|_| ERROR.to_string())
}

pub(crate) fn load() -> Result<Option<Captions>> {
    let path = UserFile::FatalShadowsSubtitles.path()?;
    if !path.try_exists().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    File::open(&path)
        .and_then(|file| file.take(65536).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    decode(&bytes).map(Some)
}

#[cfg(not(target_os = "android"))]
pub(crate) fn remove() -> Result<()> {
    match std::fs::remove_file(UserFile::FatalShadowsSubtitles.path()?) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::kurenai::Assets;

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC and TENCHU_FATAL_SHADOWS_DISC"]
    fn kurenai_disc_fatal_shadows_timing() -> Result<()> {
        let jp = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let us = std::env::var_os("TENCHU_FATAL_SHADOWS_DISC").unwrap();
        assert!(read(jp.as_ref()).is_err());
        let jp = Assets::open(source::open_disc(jp.as_ref())?)?;
        let text = read(us.as_ref())?;
        let mut bytes = postcard::to_allocvec(&text).unwrap();
        let text = decode(&bytes)?;
        bytes[77] ^= 1;
        assert!(decode(&bytes).is_err());
        let count = |ep, scene, cut, frame| {
            text.rows(ep, scene, cut, frame)
                .unwrap()
                .iter()
                .filter(|line| !line.is_empty())
                .count()
        };
        // The second row clears, then a line survives a blank slot and a cut.
        assert_eq!(count(0, 0, 24, 32), 2);
        assert_eq!(count(0, 0, 24, 204), 0);
        assert_eq!(count(0, 0, 24, 308), 1);
        assert_eq!(count(0, 0, 25, 38), 0);
        // Kurenai shows one continuous caption across this US gap.
        assert_eq!(count(3, 1, 8, 181), 1);
        assert_eq!(count(3, 1, 8, 182), 0);
        assert_eq!(count(3, 1, 8, 190), 1);
        assert_ne!(text.rows(3, 1, 8, 181), text.rows(3, 1, 8, 190));
        // Independently counted in the two discs' EVDv tracks, including
        // both story branches and the longer cuts in Japanese episodes 1/2.
        let mut frames = [0; 3];
        let mut scenes = 0;
        for episode in 0..18 {
            for scene in jp.cutscenes(episode)?.scenes {
                let id = scene.definition.id;
                if scene.captions.is_empty() {
                    assert!(text.rows(episode.into(), id, 0, 0).is_none());
                    continue;
                }
                scenes += 1;
                for (cut, block) in scene.cuts.iter().enumerate() {
                    for frame in 0..block.duration {
                        frames[count(episode.into(), id, cut, frame.into())] += 1;
                    }
                }
            }
        }
        assert_eq!(scenes, 60);
        assert_eq!(frames, [190796, 90168, 8406]);
        Ok(())
    }
}
