//! TgMD character model directory.
use crate::{Result, slice};

pub(super) fn initial_parts(file: &[u8]) -> Result<u32> {
    let bytes = slice(file, 0, 400)?;
    let present = |word: usize| bytes[word * 4..][..4] != [0xff; 4];
    let mut parts = 0;
    for channel in 0..4 {
        let near = 10 + 9 * channel;
        let far = near + 36;
        let lengths = if channel < 2 { [9, 9] } else { [7, 2] };
        if (near..near + lengths[0]).any(present) || (far..far + lengths[1]).any(present) {
            parts |= 0x100 << channel;
        }
    }
    if (93..100).step_by(2).any(present) {
        parts |= 0x1000;
    }
    if present(5) {
        parts |= 0x2000;
    }
    Ok(parts)
}

#[test]
fn shape_presence_precedes_missing_lod_substitution() {
    let mut data = [0xff; 400];
    for field in [5, 10, 10 + 9, 10 + 18 + 7, 46 + 18 + 2, 46 + 27 + 1, 92] {
        data[field * 4] = 0;
    }
    assert_eq!(initial_parts(&data).unwrap(), 0x2b00);
    data[99 * 4] = 0;
    assert_eq!(initial_parts(&data).unwrap(), 0x3b00);
    assert!(initial_parts(&data[..399]).is_err());
}
