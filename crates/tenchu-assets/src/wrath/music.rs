use crate::{
    ReadAt, Result,
    audio::stream::{Encoding, Track},
    disc::Disc,
    u32_le,
};

pub fn tracks(disc: &Disc<impl ReadAt>) -> Result<Vec<Track>> {
    let executable = super::executable(disc)?;
    let positions = super::address(&executable, 0x3c3b80, 63 * 4)?;
    let sizes = super::address(&executable, 0x3c3c7c, 63 * 4)?;
    let file = disc.find("BIN/IS.BIN")?;
    (0..63)
        .map(|i| {
            let start = u32_le(positions, i * 4)?;
            let size = u32_le(sizes, i * 4)?;
            let end = start.checked_add(size).ok_or("WoH music extent overflow")?;
            if size == 0
                || end > file.size
                || !start.is_multiple_of(1024)
                || !size.is_multiple_of(1024)
            {
                return Err("Invalid WoH music table".into());
            }
            Ok(Track {
                encoding: Encoding::Ps2Pcm,
                path: "BIN/IS.BIN".into(),
                channel: 0,
                start,
                end,
                repeat: true,
            })
        })
        .collect()
}

pub fn label(index: usize, track: &Track) -> String {
    let seconds = (track.end - track.start) / (48000 * 4);
    format!(
        "Disc track {:02} · {}:{:02}",
        index + 1,
        seconds / 60,
        seconds % 60
    )
}
