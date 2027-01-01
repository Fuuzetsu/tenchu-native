//! One-time import. Read only the English caption resources, then release
//! the source image. This disc is never a candidate for booting Kurenai.
use crate::{
    source,
    storage::{self, UserFile},
};
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path};
use tenchu_assets::{Result, kurenai::cutscene::fatal_shadows::Captions};

pub(crate) fn read(path: &Path) -> Result<Captions> {
    Captions::import(&source::open_disc(path)?)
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
