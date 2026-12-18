//! Model slots belong to the scene. Mesh swaps retain the animation
//! bank and two high flag bits held by each destination slot.
use super::*;
use crate::host::op;

const COUNT: u32 = tenchu_assets::darkness::motions::MODEL_SLOTS as u32;
pub(super) const SIZE: u32 = 0x110;
const READY: u32 = 0x20000;
const UNAVAILABLE: u32 = 0x10000;
const KEEP_FLAGS: u32 = 0x180000;

pub(super) fn animation(ram: &Memory<'_>, slots: u32, id: u32) -> Result<u32> {
    ram.read(slots.wrapping_add(id.wrapping_mul(SIZE)).wrapping_add(8))
}

pub(super) fn ready(ram: &Memory<'_>, slots: u32, id: u32) -> Result<bool> {
    Ok(id < COUNT && ram.read::<u32>(slots + id * SIZE + 12)? & (READY | UNAVAILABLE) == READY)
}

pub(super) fn mesh(ram: &Memory<'_>, slots: u32, id: u32) -> Result<u32> {
    if ready(ram, slots, id)? {
        ram.read(slots + id * SIZE)
    } else {
        Ok(0)
    }
}

fn reset(ram: &mut Memory<'_>, slots: u32) -> Result<()> {
    ram.fill(slots, (COUNT * SIZE) as usize, |all| {
        for slot in all.chunks_exact_mut(SIZE as usize) {
            slot[..16].fill(0);
            slot[16..52].fill(0xff);
            slot[56..].fill(0xff);
        }
        Ok(())
    })
}

fn swap(ram: &mut Memory<'_>, a: u32, b: u32) -> Result<()> {
    let mut first = ram.read::<[u32; 4]>(a)?;
    let mut second = ram.read::<[u32; 4]>(b)?;
    if first[3] & second[3] & READY == 0 {
        return Ok(());
    }
    std::mem::swap(&mut first[0], &mut second[0]);
    std::mem::swap(&mut first[1], &mut second[1]);
    let toggle = (first[3] ^ second[3]) & !KEEP_FLAGS;
    first[3] ^= toggle;
    second[3] ^= toggle;
    ram.write(a, bytes_of(&first))?;
    ram.write(b, bytes_of(&second))?;
    // The original memcpy includes exactly one byte of parts[0].
    let part = ram.read::<u8>(a + 16)?;
    ram.write(a + 16, &[ram.read::<u8>(b + 16)?])?;
    ram.write(b + 16, &[part])
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    service: u32,
    [slots, id, other, _]: [u32; 4],
) -> Result<u32> {
    match service {
        op::ModelSlots => reset(ram, slots)?,
        op::AnimationBank => return animation(ram, slots, id),
        op::ModelMesh => return mesh(ram, slots, id),
        op::ModelReady => return Ok(u32::from(ready(ram, slots, id)?)),
        op::SwapModels if id < COUNT && other < COUNT => {
            swap(ram, slots + id * SIZE, slots + other * SIZE)?
        }
        op::DropModel if id < COUNT => ram.write(slots + id * SIZE, &[0; 16])?,
        _ => return Err("Invalid RFD model slot".into()),
    }
    Ok(0)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    fn swapped_models_keep_banks_and_only_trade_the_low_part_byte() -> Result<()> {
        let mut bytes = vec![0; SIZE as usize * 2];
        let mut ram = Memory(&mut bytes);
        ram.write(0, bytes_of(&[1, 2, 3, READY | 0x80004, 0xaabbccdd]))?;
        ram.write(SIZE, bytes_of(&[4, 5, 6, READY | 0x100008, 0x11223344]))?;
        swap(&mut ram, 0, SIZE)?;
        assert_eq!(
            ram.read::<[u32; 5]>(0)?,
            [4, 5, 3, READY | 0x80008, 0xaabbcc44]
        );
        assert_eq!(
            ram.read::<[u32; 5]>(SIZE)?,
            [1, 2, 6, READY | 0x100004, 0x112233dd]
        );
        Ok(())
    }
    #[test]
    fn unavailable_blocks_lookup_but_does_not_prevent_a_swap() -> Result<()> {
        let mut bytes = vec![0; SIZE as usize * 2];
        let mut ram = Memory(&mut bytes);
        ram.write(0, bytes_of(&[1, 0, 0, READY | UNAVAILABLE]))?;
        ram.write(SIZE, bytes_of(&[2, 0, 0, READY]))?;
        assert_eq!(mesh(&ram, 0, 0)?, 0);
        swap(&mut ram, 0, SIZE)?;
        assert_eq!(mesh(&ram, 0, 0)?, 2);
        assert_eq!(mesh(&ram, 0, 1)?, 0);
        assert_eq!(mesh(&ram, 0, COUNT)?, 0);
        Ok(())
    }
}
