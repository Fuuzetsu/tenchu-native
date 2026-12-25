use super::*;

pub(super) fn camera(ram: &Memory<'_>, device: u32) -> Result<[Matrix; 2]> {
    ram.read(device + std::mem::offset_of!(crate::Device, transforms) as u32)
}

pub(crate) fn test(ram: &Memory<'_>, [device, lower, upper, _]: [u32; 4]) -> Result<u32> {
    Ok(u32::from(outside(
        camera(ram, device)?,
        ram.read(lower)?,
        ram.read(upper)?,
    )))
}

pub(super) fn widescreen(mut camera: [Matrix; 2]) -> [Matrix; 2] {
    for row in &mut camera[1] {
        row[0] *= 0.75;
    }
    camera
}

pub(super) fn outside([view, projection]: [Matrix; 2], low: [f32; 3], high: [f32; 3]) -> bool {
    let clip = math::multiply(view, projection);
    let mut planes = [false; 6];
    for x in [low[0], high[0]] {
        for y in [low[1], high[1]] {
            for z in [low[2], high[2]] {
                let [mut x, mut y, _, w] = math::transform(&clip, [x, y, z, 1.]);
                if (-100. ..=100.).contains(&w) && low[1] != high[1] {
                    return false;
                }
                x /= w;
                y /= w;
                if w < 0. {
                    x *= -1.;
                    y *= -1.;
                }
                // Different corners can satisfy opposite planes.
                planes[0] |= w >= 0.;
                planes[1] |= w <= 5000.;
                planes[2] |= x >= -1.;
                planes[3] |= x <= 1.;
                planes[4] |= y >= -1.;
                planes[5] |= y <= 1.;
            }
        }
    }
    !planes.into_iter().all(|p| p)
}

#[test]
fn height_bypasses_the_planes_only_inside_the_near_interval() {
    let mut projection = math::IDENTITY;
    let outside_at = |projection: Matrix, y: f32| {
        outside([math::IDENTITY, projection], [200., 0., 0.], [300., y, 1.])
    };
    projection[3][3] = -100.;
    assert!(outside_at(projection, 0.));
    assert!(!outside_at(projection, 1.));
    projection[3][3] = -101.;
    assert!(outside_at(projection, 1.));
    projection[3][3] = 5000.;
    assert!(!outside_at(projection, 1.));
    projection[3][3] = 5001.;
    assert!(outside_at(projection, 1.));
}
