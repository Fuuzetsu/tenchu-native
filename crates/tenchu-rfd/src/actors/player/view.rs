//! Player view locks are ignored while another actor owns the shot.
use super::*;

const OVERRIDE: u32 = 547;
const MANUAL: u16 = 2 | 4 | 8;

pub(crate) fn state(ram: &Memory<'_>, camera: u32) -> Result<i32> {
    if matches!(ram.read::<i32>(camera + 524)?, 49 | 50) {
        return Ok(0);
    }
    let state = ram.read::<i16>(camera + 540)?;
    let forced = ram.read::<u8>(camera + OVERRIDE)?;
    Ok(if state == 2 || forced == 1 {
        1
    } else if forced == 2 {
        2
    } else {
        i32::from(state)
    })
}

pub(crate) fn lock(
    ram: &mut Memory<'_>,
    binding: u32,
    controller: u32,
    locked: bool,
) -> Result<()> {
    if binding == 0 || ram.read::<u32>(binding + 32)? != ram.read::<u32>(binding + 36)? {
        return Ok(());
    }
    let mode = if locked { 2 } else { 0 };
    ram.write(controller + OVERRIDE, &[mode])?;
    let flags = ram.read::<u16>(binding + 40)? & !MANUAL | u16::from(mode);
    ram.write(binding + 40, bytes_of(&flags))
}

pub(crate) fn reset(ram: &mut Memory<'_>, actor: u32, binding: u32, controller: u32) -> Result<()> {
    if binding == 0 || ram.read::<u16>(binding + 40)? & MANUAL == 0 {
        ram.write(actor + CAMERA, &[0; 4])
    } else {
        lock(ram, binding, controller, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_override_loses_priority_to_a_shot_or_a_transition_and_cannot_leak_from_a_borrowed_view()
    -> Result<()> {
        let mut ram = Memory(&mut [0; 900]);
        let binding = 64;
        let camera = 208;
        ram.write(binding + 32, bytes_of(&[12u32, 28]))?;
        ram.write(binding + 40, bytes_of(&28u16))?;
        lock(&mut ram, binding, camera, true)?;
        assert_eq!(state(&ram, camera)?, 0);
        ram.write(binding + 36, bytes_of(&12u32))?;
        lock(&mut ram, binding, camera, true)?;
        assert_eq!(ram.read::<u16>(binding + 40)?, 18);
        assert_eq!(state(&ram, camera)?, 2);
        ram.write(camera + 540, bytes_of(&2i16))?;
        assert_eq!(state(&ram, camera)?, 1);
        ram.write(camera + 524, bytes_of(&49i32))?;
        assert_eq!(state(&ram, camera)?, 0);
        Ok(())
    }
}
