//! Packed menu pages use separate streams for flags, literals and dictionary
//! references. References are absolute positions in a 4 KiB circular window.
use crate::{Result, u16_le, u32_le};

pub fn unpack(input: &[u8], output: &mut [u8]) -> Result<usize> {
    let mut literal = u32_le(input, 0)? as usize;
    let mut pair = u32_le(input, 4)? as usize;
    if !(8..=input.len()).contains(&literal) || !(8..=input.len()).contains(&pair) {
        return Err("Invalid RFD packed entry header".into());
    }
    let mut window = [0; 4096];
    let mut written = 0;
    let mut flags_at = 8;
    loop {
        let flags = u32_le(input, flags_at)?;
        flags_at += 4;
        for bit in (0..32).rev() {
            let mut put = |window: &mut [u8; 4096], value| -> Result<()> {
                *output
                    .get_mut(written)
                    .ok_or("RFD packed entry exceeds its buffer")? = value;
                written += 1;
                window[written & 4095] = value;
                Ok(())
            };
            if flags & (1 << bit) != 0 {
                put(
                    &mut window,
                    *input.get(literal).ok_or("Missing RFD literal")?,
                )?;
                literal += 1;
            } else {
                let code = usize::from(u16_le(input, pair)?);
                pair += 2;
                let from = code >> 4;
                if from == 0 {
                    return Ok(written);
                }
                for i in 0..(code & 15) + 2 {
                    let value = window[(from + i) & 4095];
                    put(&mut window, value)?;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_run_reads_the_bytes_just_written() -> Result<()> {
        let bytes = [
            16, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0xc0, 0x15, 0, 0x0f, 0, b'a', b'b',
        ];
        let mut out = [0xff; 10];
        assert_eq!(unpack(&bytes, &mut out)?, 9);
        assert_eq!(&out, b"ababababa\xff");
        assert!(unpack(&bytes, &mut out[..8]).is_err());
        assert!(unpack(&bytes[..17], &mut out).is_err());
        Ok(())
    }
}
