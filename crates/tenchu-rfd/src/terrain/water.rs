//! A positive site emits ripples. Shallows suppress dust but do not
//! create ripples. Either result can leave the caller's height untouched.
use super::{Terrain, Vec3};
use crate::host::Memory;
use tenchu_assets::Result;

const DRY: (i32, Option<f32>) = (0, None);
const SHALLOW: (i32, Option<f32>) = (-1, None);

fn region(
    stage: i32,
    p: Vec3,
    shallows: &[[f32; 4]; 2],
    ground: impl FnOnce() -> f32,
) -> (i32, Option<f32>) {
    let inside =
        |left, right, back, front| (left..right).contains(&p.x) && (back..front).contains(&p.z);
    let y = p.y;
    let surface = |height| (1, Some(height));
    let near = |height: f32| {
        if y < height - 50. {
            DRY
        } else {
            surface(height)
        }
    };
    match stage {
        0 | 16 | 28 => {
            let status = if stage == 28 { -1 } else { 1 };
            if inside(9000., 11000., -7500., -5600.) {
                let snap = !y.is_nan() && !(-700. ..=-20.).contains(&y);
                (status, snap.then_some(-20.))
            } else if inside(12050., 12750., -7200., -6350.) && y > -500. {
                DRY
            } else if y < ground() - 20. {
                SHALLOW
            } else {
                (status, None)
            }
        }
        1 if inside(7050., 8250., -23850., -22500.) => surface(-889.),
        1 if inside(6600., 7800., -21400., -14100.) || inside(6600., 7300., -21750., -21400.) => {
            surface(-1123.)
        }
        3 if inside(5541., 6510., -2782., -1824.) => near(-1020.),
        3 if inside(-292., 822., -12016., -6913.) || inside(822., 7878., -12016., -11137.) => {
            near(-201.)
        }
        4 if inside(1200., 4800., -19500., -16950.) => surface(-5330.),
        4 if inside(10466., 12610., -7855., -5711.) => surface(-3568.),
        4 if inside(13600., 14450., -8250., -7800.) => near(-2860.),
        4 if inside(14500., 15200., -8900., -8500.) => near(-2887.),
        4 if shallows.iter().any(|&[l, r, b, f]| inside(l, r, b, f)) => {
            if y < ground() - 50. {
                DRY
            } else {
                SHALLOW
            }
        }
        5 if inside(0., 1498., -14699., -13400.) => near(-633.),
        7 if inside(2165., 2535., -6750., -4350.) || inside(3665., 4035., -6750., -4350.) => {
            surface(-325.)
        }
        29 if y > -1250.
            && (inside(11800., 12000., -3350., -1550.)
                || inside(7750., 12000., -3650., -3350.)
                || inside(2750., 3000., -5850., -5000.)
                || inside(2750., 3550., -5000., -4750.)
                || inside(3300., 3600., -4000., -3200.)
                || inside(2700., 3300., -3450., -3200.)) =>
        {
            surface(-1230.)
        }
        29 if inside(9000., 9800., -3350., -250.) && (-1050. ..-1000.).contains(&y) => {
            surface(-1060.)
        }
        29 if inside(8400., 8600., -2700., -2250.) && y > -450. => surface(-460.),
        _ => DRY,
    }
}

impl Terrain {
    pub(crate) fn water_at(
        &self,
        stage: u32,
        p: Vec3,
        shallows: &[[f32; 4]; 2],
    ) -> (i32, Option<f32>) {
        region(stage as i32, p, shallows, || self.height(p, false).0)
    }

    pub(crate) fn water(
        &self,
        ram: &mut Memory<'_>,
        shallows: &[[f32; 4]; 2],
        [point, height, stage, _]: [u32; 4],
    ) -> Result<u32> {
        let p = Vec3::from_array(ram.read(point)?);
        let (status, level) = self.water_at(stage, p, shallows);
        if height != 0
            && let Some(h) = level
        {
            ram.write(height, bytemuck::bytes_of(&h))?;
        }
        Ok(status as u32)
    }
}

#[test]
fn training_suppresses_ripples_but_keeps_the_height_write() {
    let check = |stage, x, y| region(stage, Vec3::new(x, y, -6300.), &[[0.; 4]; 2], || 500.);
    assert_eq!(check(28, 9000., -701.), (-1, Some(-20.)));
    assert_eq!(check(28, 9000., -700.), SHALLOW);
    assert_eq!(check(16, 9000., -20.), (1, None));
    assert_eq!(check(16, 9000., -19.), (1, Some(-20.)));
    assert_eq!(check(16, 11000., -19.), SHALLOW);
}

#[test]
fn passage_height_band_includes_only_the_lower_endpoint() {
    let check = |y| region(29, Vec3::new(9000., y, -1500.), &[[0.; 4]; 2], || 0.);
    assert_eq!(check(-1051.), DRY);
    assert_eq!(check(-1050.), (1, Some(-1060.)));
    assert_eq!(check(-1000.), DRY);
}
