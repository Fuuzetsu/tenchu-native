//! Pipe local PSP streams to the host media decoder. The audio worker also
//! uses this adapter for imported tracks in the connected-disc library.
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use tenchu_assets::{
    ReadAt, Result,
    audio::stream::{Clip, Track},
    disc::Disc,
};

pub(crate) struct Decoder(Child);
impl Drop for Decoder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Decoder {
    pub(crate) fn open(bytes: Vec<u8>, video: bool) -> Result<Self> {
        let player =
            std::env::var_os("TENCHU_FFMPEG").or_else(|| std::env::var_os("TENCHU_TAIZEN_MEDIA"));
        #[cfg(windows)]
        let player = player.or_else(|| {
            let sibling = std::env::current_exe()
                .ok()?
                .with_file_name("tenchu-media.exe");
            sibling.is_file().then(|| sibling.into_os_string())
        });
        let mut cmd = Command::new(player.unwrap_or_else(|| "ffmpeg".into()));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        cmd.args([
            "-nostdin",
            "-loglevel",
            "error",
            "-protocol_whitelist",
            "pipe",
            "-i",
            "pipe:0",
        ]);
        if video {
            cmd.args([
                "-an",
                "-pix_fmt",
                "rgba",
                "-vf",
                "scale=480:272",
                "-f",
                "rawvideo",
            ]);
        } else {
            cmd.args(["-vn", "-ac", "2", "-ar", "48000", "-f", "f32le"]);
        }
        let mut decoder = Self(
            cmd.arg("pipe:1")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|e| {
                    format!("Cannot start Taizen media decoder. Check TENCHU_FFMPEG. {e}")
                })?,
        );
        let mut input = decoder.0.stdin.take().unwrap();
        std::thread::spawn(move || {
            let _ = input.write_all(&bytes);
        });
        Ok(decoder)
    }
    pub(crate) fn read(&mut self, buf: &mut [u8]) -> usize {
        let mut n = 0;
        let output = self.0.stdout.as_mut().unwrap();
        while n < buf.len() {
            match output.read(&mut buf[n..]) {
                Ok(0) | Err(_) => break,
                Ok(count) => n += count,
            }
        }
        n
    }
}

pub(super) fn clip(
    disc: &Disc<crate::source::DiscSource>,
    track: &Track,
    cancelled: impl Fn() -> bool,
) -> Result<Option<Clip>> {
    let file = disc.find(&track.path)?;
    if file.directory || file.size > 16 * 1024 * 1024 || file.size != track.end {
        return Err("Invalid Taizen music file".into());
    }
    let mut input = Decoder::open(disc.file(&file).read(0, file.size as usize)?, false)?;
    let mut frames = Vec::new();
    let mut block = [[0f32; 2]; 2048];
    while !cancelled() {
        let bytes = input.read(bytemuck::cast_slice_mut(&mut block));
        if bytes == 0 {
            if frames.is_empty() || !input.0.wait().map_err(|e| e.to_string())?.success() {
                return Err("Could not decode the Taizen music cue".into());
            }
            return Ok(Some(Clip {
                rate: 48_000,
                frames,
            }));
        }
        if !bytes.is_multiple_of(8) || frames.len() >= 48_000 * 360 {
            return Err("Invalid Taizen music stream length".into());
        }
        frames.extend(
            block[..bytes / 8]
                .iter()
                .map(|frame| frame.map(|sample| (sample * 32768.).round() as i16)),
        );
    }
    Ok(None)
}
