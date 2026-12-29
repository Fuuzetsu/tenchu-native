//! MPEG-2 frame pictures. I and P pictures replace the reference pair in
//! decoding order while B pictures are presented between those references.
use super::{
    bits::Bits,
    coefficients::{Coding, Matrices},
};
use crate::{Result, pixels::Image};

mod prediction;
use prediction::{Motion, References};

const INTRA: u8 = 1;
const PATTERN: u8 = 2;
const BACKWARD: u8 = 4;
const FORWARD: u8 = 8;
const QUANT: u8 = 16;

#[derive(Default)]
pub(super) struct Decoder {
    size: [usize; 2],
    matrices: Matrices,
    previous: Option<Picture>,
    next: Option<Picture>,
}

struct Picture {
    planes: [Vec<u8>; 3],
    width: usize,
    height: usize,
}

impl Picture {
    fn new([width, height]: [usize; 2]) -> Self {
        let size = width * height;
        Self {
            width,
            height,
            planes: [vec![0; size], vec![0; size / 4], vec![0; size / 4]],
        }
    }

    fn image(&self) -> Image {
        let [y, cb, cr] = &self.planes;
        let width = self.width;
        let mut rgba = Vec::with_capacity(y.len() * 4);
        for row in 0..self.height {
            for x in 0..width {
                let at = (row / 2) * (width / 2) + x / 2;
                let luma = (i32::from(y[row * width + x]) - 16).max(0);
                let u = i32::from(cb[at]) - 128;
                let v = i32::from(cr[at]) - 128;
                let base = (149 * luma) >> 6;
                let component = |offset: i32| ((base + offset + 1) >> 1).clamp(0, 255) as u8;
                rgba.extend_from_slice(&[
                    component((204 * v) >> 6),
                    component(((-50 * u) >> 6) + ((-104 * v) >> 6)),
                    component((258 * u) >> 6),
                    255,
                ]);
            }
        }
        Image {
            size: [width as u32, self.height as u32],
            rgba,
        }
    }

    fn write(
        &mut self,
        address: usize,
        block: usize,
        field: bool,
        intra: bool,
        values: &[i32; 64],
    ) {
        let channel = block.saturating_sub(3);
        let chroma = channel != 0;
        let mb = if chroma { 8 } else { 16 };
        let stride = self.width >> usize::from(chroma);
        let columns = self.width / 16;
        let mut x = address % columns * mb;
        let mut y = address / columns * mb;
        if !chroma {
            x += (block & 1) * 8;
            y += (block >> 1) * if field { 1 } else { 8 };
        }
        let step = if field && !chroma { 2 } else { 1 };
        for (line, samples) in values.chunks_exact(8).enumerate() {
            let at = (y + step * line) * stride + x;
            let destination = &mut self.planes[channel][at..at + 8];
            for (pixel, &sample) in destination.iter_mut().zip(samples) {
                let prediction = if intra { 0 } else { i32::from(*pixel) };
                *pixel = (sample + prediction).clamp(0, 255) as u8;
            }
        }
    }
}

fn start(bytes: &[u8]) -> Option<usize> {
    (0..bytes.len().saturating_sub(3))
        .find(|&i| bytes[i + 2] == 1 && bytes[i] == 0 && bytes[i + 1] == 0)
}

impl Decoder {
    pub fn finish(&mut self) -> Option<Image> {
        self.next.take().map(|picture| picture.image())
    }

    fn sequence(&mut self, bits: &mut Bits<'_>) -> Result<()> {
        let width = bits.get(12)?;
        let height = bits.get(12)?;
        if width != 640 || !matches!(height, 448 | 480) {
            return Err(format!(
                "Unsupported Kurenai movie resolution {width}x{height}"
            ));
        }
        if self.size[0] != 0 && self.size != [width, height] {
            return Err("MPEG-2 movie resolution changed within one stream".into());
        }
        self.size = [width, height];
        bits.skip(8 + 18 + 1 + 10 + 1)?;
        self.matrices.read(bits)
    }

    pub fn read(&mut self, mut bytes: &[u8]) -> Result<Option<Image>> {
        let mut header = Header::default();
        let mut result = None;
        while let Some(at) = start(bytes) {
            let code = bytes[at + 3];
            bytes = &bytes[at + 4..];
            let end = start(bytes).unwrap_or(bytes.len());
            let mut bits = Bits::new(&bytes[..end]);
            match code {
                0xb3 => self.sequence(&mut bits)?,
                0 => {
                    bits.skip(10)?;
                    header.kind = bits.get(3)? as u8;
                    if !matches!(header.kind, 1..=3) || self.size[0] == 0 {
                        return Err("Invalid Kurenai MPEG-2 picture".into());
                    }
                    result = Some(Picture::new(self.size));
                }
                0xb5 if bits.get(4)? == 8 => header.read(&mut bits)?,
                1..=0xaf => {
                    let output = result.as_mut().ok_or("MPEG-2 slice without picture")?;
                    let references = if header.kind == 3 {
                        [self.previous.as_ref(), self.next.as_ref()]
                    } else {
                        [self.next.as_ref(), None]
                    };
                    header
                        .slice(code, bits, &self.matrices, output, references)
                        .map_err(|err| {
                            format!("MPEG-2 picture type {} slice {code}: {err}", header.kind)
                        })?;
                }
                _ => {}
            }
            bytes = &bytes[end..];
        }
        let picture = result.ok_or("Missing MPEG-2 picture")?;
        if header.kind == 3 {
            Ok(Some(picture.image()))
        } else {
            self.previous = self.next.replace(picture);
            Ok(self.previous.as_ref().map(Picture::image))
        }
    }
}

#[derive(Default)]
struct Header {
    kind: u8,
    f_code: [[usize; 2]; 2],
    coding: Coding,
    frame_prediction: bool,
    top_first: bool,
}

impl Header {
    fn read(&mut self, bits: &mut Bits<'_>) -> Result<()> {
        for direction in &mut self.f_code {
            for f in direction {
                *f = bits.get(4)?;
            }
        }
        self.coding.precision = bits.get(2)? as u8;
        if bits.get(2)? != 3 {
            return Err("Unexpected MPEG-2 field picture".into());
        }
        self.top_first = bits.flag()?;
        self.frame_prediction = bits.flag()?;
        if bits.flag()? {
            return Err("Unexpected MPEG-2 concealment vectors".into());
        }
        self.coding.nonlinear = bits.flag()?;
        self.coding.intra_vlc = bits.flag()?;
        self.coding.alternate = bits.flag()?;
        Ok(())
    }

    fn slice(
        &self,
        code: u8,
        mut bits: Bits<'_>,
        matrices: &Matrices,
        output: &mut Picture,
        references: References<'_>,
    ) -> Result<()> {
        let mut scale = self.coding.scale(&mut bits)?;
        while bits.flag()? {
            bits.skip(8)?;
        }
        let mut dc = self.coding.reset_dc();
        let mut motion = Motion::default();
        let mut address = usize::from(code - 1) * (output.width / 16);
        let mut first = true;
        while bits.remaining() != 0 && bits.peek(23) != 0 {
            let skip = increment(&mut bits)? - 1;
            if address + skip >= output.width * output.height / 256 {
                return Err("Macroblock outside decoded frame".into());
            }
            if skip > 0 && !first {
                dc = self.coding.reset_dc();
                for at in address..address + skip {
                    motion.skipped(self.kind);
                    motion.predict(at, output, references)?;
                }
            }
            first = false;
            address += skip;
            let flags = macroblock_type(&mut bits, self.kind)?;
            let intra = flags & INTRA != 0;
            let mode = if flags & (FORWARD | BACKWARD) != 0 && !self.frame_prediction {
                bits.get(2)?
            } else {
                2
            };
            let field = !self.frame_prediction && flags & (PATTERN | INTRA) != 0 && bits.flag()?;
            if flags & QUANT != 0 {
                scale = self.coding.scale(&mut bits)?;
            }
            if intra {
                motion = Motion::default();
            } else {
                dc = self.coding.reset_dc();
                motion.read(&mut bits, flags, mode, self)?;
                motion.predict(address, output, references)?;
            }
            let pattern = if intra {
                63
            } else if flags & PATTERN != 0 {
                coded_pattern(&mut bits)?
            } else {
                0
            };
            for block in 0usize..6 {
                if pattern & (32 >> block) != 0 {
                    let samples = self.coding.block(
                        &mut bits,
                        matrices,
                        scale,
                        intra,
                        block.saturating_sub(3),
                        &mut dc,
                    )?;
                    output.write(address, block, field, intra, &samples);
                }
            }
            address += 1;
        }
        Ok(())
    }
}

// The address and macroblock-type tables are prefix codes (H.262 B.1-B.4).
fn increment(bits: &mut Bits<'_>) -> Result<usize> {
    let mut base = 0;
    loop {
        if bits.flag()? {
            return Ok(base + 1);
        }
        let prefix = bits.peek(10);
        let (length, end) = match prefix {
            512.. => (2, 5),
            256.. => (3, 7),
            128.. => (4, 9),
            96.. => (6, 15),
            48.. => (7, 21),
            36.. => (9, 39),
            24.. => (10, 57),
            8 => {
                bits.skip(10)?;
                base += 33;
                continue;
            }
            _ => return Err("Invalid MPEG-2 macroblock address".into()),
        };
        return Ok(base + end - bits.get(length)?);
    }
}

fn macroblock_type(bits: &mut Bits<'_>, kind: u8) -> Result<u8> {
    if kind == 1 {
        return if bits.flag()? {
            Ok(INTRA)
        } else if bits.flag()? {
            Ok(INTRA | QUANT)
        } else {
            Err("Invalid I macroblock".into())
        };
    }
    let code = bits.peek(6);
    let (length, flags) = if kind == 2 {
        match code {
            32.. => (1, FORWARD | PATTERN),
            16.. => (2, PATTERN),
            8.. => (3, FORWARD),
            6.. => (5, INTRA),
            4.. => (5, QUANT | FORWARD | PATTERN),
            2.. => (5, QUANT | PATTERN),
            1 => (6, QUANT | INTRA),
            _ => return Err("Invalid P macroblock".into()),
        }
    } else {
        match code {
            48.. => (2, FORWARD | BACKWARD | PATTERN),
            32.. => (2, FORWARD | BACKWARD),
            24.. => (3, BACKWARD | PATTERN),
            16.. => (3, BACKWARD),
            12.. => (4, FORWARD | PATTERN),
            8.. => (4, FORWARD),
            6.. => (5, INTRA),
            4.. => (5, QUANT | FORWARD | BACKWARD | PATTERN),
            3 => (6, QUANT | FORWARD | PATTERN),
            2 => (6, QUANT | BACKWARD | PATTERN),
            1 => (6, QUANT | INTRA),
            _ => return Err("Invalid B macroblock".into()),
        }
    };
    bits.skip(length)?;
    Ok(flags)
}

fn coded_pattern(bits: &mut Bits<'_>) -> Result<u8> {
    let (length, base, codes): (usize, usize, &[u8]) = match bits.peek(9) {
        448.. => (3, 7, &[60]),
        320.. => (4, 10, &[32, 16, 8, 4]),
        128.. => (5, 8, &[62, 2, 61, 1, 56, 52, 44, 28, 40, 20, 48, 12]),
        96.. => (6, 12, &[63, 3, 36, 24]),
        64.. => (7, 16, &[34, 18, 10, 6, 33, 17, 9, 5]),
        8.. => (
            8,
            4,
            &[
                58, 54, 46, 30, 57, 53, 45, 29, 38, 26, 37, 25, 43, 23, 51, 15, 42, 22, 50, 14, 41,
                21, 49, 13, 35, 19, 11, 7,
            ],
        ),
        1.. => (9, 1, &[0, 39, 27, 59, 55, 47, 31]),
        0 => return Err("Invalid MPEG-2 coded block pattern".into()),
    };
    Ok(codes[bits.get(length)? - base])
}
