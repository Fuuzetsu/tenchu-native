use chd::{
    Chd,
    metadata::{KnownMetadata, MetadataTag},
    read::ChdReader,
};
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
    path::Path,
    sync::{Arc, Mutex},
};
use tenchu_assets::{ReadAt, Result, cache::PAGE_SIZE, check_span, cue, disc::Disc};
#[path = "source_archive.rs"]
pub(crate) mod archive;
pub use archive::resolve_disc;
pub const DISC_EXTENSIONS: &[&str] = &[
    "cue", "bin", "iso", "chd", "xiso", "zip", "tar", "gz", "tgz", "zst", "tzst", "xz", "txz",
];

enum Image {
    Plain(File),
    Chd {
        reader: Box<ChdReader<BufReader<File>>>,
        cd_sector: Option<u64>,
    },
}

impl Image {
    fn chd(file: File) -> Result<(Self, u64)> {
        let mut chd = Chd::open(BufReader::new(file), None).map_err(|e| format!("CHD: {e}"))?;
        let length = chd.header().logical_bytes();
        let (cd_sector, length) = match chd.header().unit_bytes() {
            2048 => (None, length),
            2448 => {
                let track = chd
                    .metadata_refs()
                    .flatten()
                    .find(|m| {
                        m.metatag() == KnownMetadata::CdRomTrack.metatag()
                            || m.metatag() == KnownMetadata::CdRomTrack2.metatag()
                    })
                    .ok_or("Missing CHD track metadata")?;
                let meta = track.read(chd.inner()).map_err(|e| format!("CHD: {e}"))?;
                let (bytes, length) = cd_layout(&meta.value, length)?;
                (Some(bytes), length)
            }
            _ => return Err("Expected a PlayStation CD or DVD CHD".into()),
        };
        Ok((
            Self::Chd {
                reader: Box::new(ChdReader::new(chd)),
                cd_sector,
            },
            length,
        ))
    }
}

// Present just the first data track, as for a BIN/CUE. Raw sectors must
// retain their XA subheaders and payload, but not the 96-byte CD subcode.
fn cd_layout(metadata: &[u8], length: u64) -> Result<(u64, u64)> {
    let line = std::str::from_utf8(metadata).map_err(|_| "Invalid CHD track metadata")?;
    let field = |key| {
        line.trim_end_matches('\0')
            .split_ascii_whitespace()
            .find_map(|s| s.strip_prefix(key))
    };
    let bytes = match field("TYPE:") {
        Some("MODE2_RAW" | "MODE1_RAW") => 2352,
        Some("MODE2" | "MODE2_FORM_MIX") => 2336,
        Some("MODE1" | "MODE2_FORM1") => 2048,
        _ => return Err("Expected a data track at the start of the CHD".into()),
    };
    let frames = field("FRAMES:")
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&n| n > 0 && n <= length / 2448)
        .ok_or("Invalid CHD track length")?;
    Ok((bytes, frames * bytes))
}

fn read(reader: &mut (impl Read + Seek), offset: u64, output: &mut [u8]) -> std::io::Result<()> {
    reader.seek(SeekFrom::Start(offset))?;
    reader.read_exact(output)
}

fn read_cd(
    reader: &mut (impl Read + Seek),
    bytes: u64,
    mut offset: u64,
    mut output: &mut [u8],
) -> std::io::Result<()> {
    while !output.is_empty() {
        let within = offset % bytes;
        let count = output.len().min((bytes - within) as usize);
        read(
            reader,
            (offset / bytes) * 2448 + within,
            &mut output[..count],
        )?;
        output = &mut output[count..];
        offset += count as u64;
    }
    Ok(())
}

pub struct DiscSource {
    image: Mutex<Image>,
    length: u64,
    trace: Option<Arc<Mutex<BTreeSet<u32>>>>,
}

impl DiscSource {
    pub fn open(path: &Path) -> Result<Self> {
        let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (image, length) = if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("chd"))
        {
            Image::chd(file)?
        } else {
            let length = file.metadata().map_err(|e| e.to_string())?.len();
            (Image::Plain(file), length)
        };
        Ok(Self {
            image: Mutex::new(image),
            length,
            trace: None,
        })
    }
}

impl ReadAt for DiscSource {
    fn byte_len(&self) -> u64 {
        self.length
    }
    fn read_exact_at(&self, offset: u64, output: &mut [u8]) -> Result<()> {
        check_span(offset, output.len() as u64, self.length)?;
        if let Some(trace) = &self.trace {
            let mut pages = trace.lock().map_err(|e| e.to_string())?;
            for page in
                offset / PAGE_SIZE as u64..(offset + output.len() as u64).div_ceil(PAGE_SIZE as u64)
            {
                pages.insert(page as u32);
            }
        }
        let mut image = self.image.lock().map_err(|e| e.to_string())?;
        match &mut *image {
            Image::Plain(file) => read(file, offset, output),
            Image::Chd {
                reader,
                cd_sector: None,
            } => read(reader, offset, output),
            Image::Chd {
                reader,
                cd_sector: Some(bytes),
            } => read_cd(reader, *bytes, offset, output),
        }
        .map_err(|e| e.to_string())
    }
}

pub fn open_disc(path: &Path) -> Result<Disc<DiscSource>> {
    open_disc_recording(path, None)
}

pub fn open_disc_recording(
    path: &Path,
    trace: Option<Arc<Mutex<BTreeSet<u32>>>>,
) -> Result<Disc<DiscSource>> {
    let resolved = resolve_disc(path)?;
    let path = resolved.as_path();
    let source = |path: &Path| -> Result<DiscSource> {
        let mut source = DiscSource::open(path)?;
        source.trace = trace.clone();
        Ok(source)
    };
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("cue"))
    {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let track = cue::data_track(&text)?;
        let bin = path.parent().unwrap_or(Path::new(".")).join(track.file);
        Disc::open(source(&bin)?, track.format, track.start_sector)
    } else {
        Disc::detect(source(path)?)
    }
}

#[test]
fn chd_cd_keeps_xa_and_skips_subcode_and_trailing_tracks() {
    let (bytes, length) =
        cd_layout(b"TRACK:1 TYPE:MODE2_RAW SUBTYPE:NONE FRAMES:2", 8 * 2448).unwrap();
    assert_eq!(length, 2 * 2352);
    let mut raw = vec![0; 2 * 2448];
    raw[2350..2352].copy_from_slice(&[1, 2]);
    raw[2352..2448].fill(255);
    raw[2448..2450].copy_from_slice(&[3, 4]);
    let mut out = [0; 4];
    read_cd(&mut std::io::Cursor::new(raw), bytes, 2350, &mut out).unwrap();
    assert_eq!(out, [1, 2, 3, 4]);
    assert!(cd_layout(b"TRACK:1 TYPE:MODE2_RAW FRAMES:3", 2 * 2448).is_err());
}
