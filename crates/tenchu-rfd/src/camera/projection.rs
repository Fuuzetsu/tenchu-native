//! Camera basis, screen and clip projections, then depth bounds for both views.
mod matrix;
use super::*;
use crate::{
    math::{self, IDENTITY, Matrix},
    terrain::normalize,
};
use glam::Vec3;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Camera {
    eye: Point,
    angles: Point,
    forward: Point,
    up: Point,
    target: Point,
    focal: f32,
    far_depth: i32,
    far_distance: f32,
    far_margin: f32,
    unknown: i32,
    near_depth: i32,
    near_distance: f32,
    near_margin: f32,
    other: Matrix,
    inverse: Matrix,
    wide: Matrix,
    clip: Matrix,
    to_screen: Matrix,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct View {
    up: Point,
    forward: Point,
    eye: Point,
    view: Matrix,
    projection: Matrix,
    unused: Matrix,
    target: Point,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Lens {
    focal: f32,
    scale_x: f32,
    scale_y: f32,
    center_x: f32,
    center_y: f32,
    min: f32,
    max: f32,
    near: f32,
    far: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Viewport {
    lens: Lens,
    screen: Matrix,
    unused: Matrix,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Context {
    camera: u32,
    view: u32,
    viewport: u32,
    output: u32,
    primary: u32,
    max_depth: f32,
    index: u32,
}

pub(crate) fn moon_lens(ram: &Memory<'_>, address: u32) -> Result<Matrix> {
    let mut lens: Lens = ram.read(address)?;
    lens.focal = 500.;
    Ok(lens.screen())
}

impl Lens {
    fn screen(self) -> Matrix {
        let Self {
            focal,
            scale_x,
            scale_y,
            center_x,
            center_y,
            min,
            max,
            near,
            far,
        } = self;
        let base = (-max * near + min * far) / (-near + far);
        let multiplier = far * near * (-min + max) / (-near + far);
        math::multiply(
            [
                [focal, 0., 0., 0.],
                [0., focal, 0., 0.],
                IDENTITY[3],
                IDENTITY[2],
            ],
            [
                [scale_x, 0., 0., 0.],
                [0., scale_y, 0., 0.],
                [0., 0., multiplier, 0.],
                [center_x, center_y, base, 1.],
            ],
        )
    }
    fn clip(self, width: f32, height: f32) -> Matrix {
        let Self {
            focal, near, far, ..
        } = self;
        let axis = |extent: f32| {
            let bound = extent / 2. * near / focal;
            2. * near / (bound - -bound)
        };
        [
            [axis(width), 0., 0., 0.],
            [0., axis(height), 0., 0.],
            [0., 0., (far + near) / (far - near), 1.],
            [0., 0., far * near * -2. / (far - near), 0.],
        ]
    }
}

fn xyz(point: Point) -> Vec3 {
    Vec3::from_slice(&point)
}

impl Camera {
    fn aim(&mut self) {
        let eye = xyz(self.eye);
        let ray = normalize(xyz(self.target) - eye);
        let level = if eye.y > 29900. && eye.y < 30100. {
            32500.
        } else {
            30000.
        };
        let up = if ray.x == 0. && ray.z == 0. {
            Vec3::new(0., 0., -1.)
        } else {
            let dot = -ray.y * (level - eye.y);
            normalize(Vec3::new(
                dot * ray.x,
                dot * ray.y + level - eye.y,
                dot * ray.z,
            ))
        };
        let up = normalize(if up.length_squared() < 0.5 {
            xyz(self.up)
        } else {
            up
        });
        let right = normalize(up.cross(ray));
        self.forward = ray.extend(1.).to_array();
        self.up = up.extend(1.).to_array();
        self.angles = matrix::angles([
            right.extend(0.).to_array(),
            self.up,
            self.forward,
            IDENTITY[3],
        ]);
    }

    fn view(&self) -> Matrix {
        let eye = xyz(self.eye);
        // The D3DX look-at call rounds the target back to world coordinates.
        let z = normalize((eye + xyz(self.forward)) - eye);
        let x = normalize(xyz(self.up).cross(z));
        let y = z.cross(x);
        [
            [x.x, y.x, z.x, 0.],
            [x.y, y.y, z.y, 0.],
            [x.z, y.z, z.z, 0.],
            [-x.dot(eye), -y.dot(eye), -z.dot(eye), 1.],
        ]
    }

    fn project(&mut self, view: &mut View, viewport: &mut Viewport, ctx: &Context) {
        self.aim();
        self.target[3] = 1.;
        viewport.lens.max = ctx.max_depth;
        viewport.lens.focal = self.focal;
        let lens = viewport.lens;
        viewport.screen = lens.screen();
        let cull = lens.clip(if ctx.index == 0 { 4000. } else { 3776. }, 4000.);
        let close = Lens {
            near: 16.,
            far: lens.far * 2.,
            ..lens
        }
        .clip(648., 452.);
        view.view = self.view();
        view.projection = math::multiply(view.view, viewport.screen);
        self.wide = math::multiply(view.view, cull);
        self.clip = math::multiply(view.view, close);
        self.to_screen = math::multiply(matrix::reduce(self.clip), view.projection);
        self.inverse = matrix::reduce(view.projection);
        view.eye = self.eye;
        view.target = self.target;
        view.forward = self.forward;
        view.up = self.up;
    }

    fn depth(&mut self, projection: Matrix) {
        let eye = xyz(self.eye);
        let delta = xyz(self.target) - eye;
        let direction = normalize(delta);
        let project = |distance: f32| {
            let v = direction * distance + eye;
            let [a, b, c, d] = projection[2];
            let z = a * v.x + b * v.y + c * v.z + d;
            // projectHomogeneous sums the last row independently of the point.
            let [a, b, c, d] = projection[3];
            let value = z * (1. / (a + b + c + d));
            if value >= 2147483648. {
                0
            } else {
                (value as i32).clamp(0, 0xffefff)
            }
        };
        self.near_depth = if self.near_margin > 0. {
            self.near_distance = (delta.length() - self.near_margin).max(0.);
            project(self.near_distance)
        } else {
            0
        };
        self.far_depth = if self.far_margin > 0. {
            self.far_distance = delta.length() + self.far_margin;
            project(self.far_distance)
        } else {
            0
        };
    }
}

fn initialize(ram: &mut Memory<'_>, cameras: u32, viewports: u32) -> Result<()> {
    for (i, center_x) in [2048., 1888., 2208.].into_iter().enumerate() {
        let lens = Lens {
            focal: 800.,
            scale_x: 1.,
            scale_y: 0.5,
            center_x,
            center_y: 2048.,
            min: 0.,
            max: 230000000.,
            near: 0.5,
            far: 6553600.,
        };
        ram.write(
            viewports + (i * size_of::<Viewport>()) as u32,
            bytes_of(&lens),
        )?;
    }
    for i in 0..4 {
        let address = cameras + (i * size_of::<Camera>()) as u32;
        let mut camera = Camera {
            eye: [0., -1500., -3000., 1.],
            target: [0., 0., 0., 1.],
            focal: 800.,
            far_margin: -1.,
            near_margin: -1.,
            far_depth: 0,
            near_depth: 0,
            unknown: 0,
            ..ram.read(address)?
        };
        camera.aim();
        ram.write(address, bytes_of(&camera))?;
    }
    Ok(())
}

pub(super) fn run(ram: &mut Memory<'_>, op: u32, a: u32, b: u32) -> Result<u32> {
    match op {
        op::InitViews => initialize(ram, a, b)?,
        op::ProjectView => {
            let ctx: Context = ram.read(a)?;
            let mut camera: Camera = ram.read(ctx.camera)?;
            let mut view = ram.read(ctx.view)?;
            let mut viewport = ram.read(ctx.viewport)?;
            camera.project(&mut view, &mut viewport, &ctx);
            ram.write(ctx.view, bytes_of(&view))?;
            ram.write(ctx.viewport, bytes_of(&viewport))?;
            // Both screens test the primary view, including the second player's bounds.
            let primary = ram.read(ctx.primary)?;
            camera.depth(primary);
            ram.write(ctx.output, bytes_of(&primary))?;
            ram.write(ctx.camera, bytes_of(&camera))?;
        }
        op::ScreenProjection => {
            let lens: Lens = ram.read(b)?;
            ram.write(a, bytes_of(&lens.screen()))?;
        }
        _ => unreachable!(),
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_sums_w_row_and_disabling_margin_keeps_previous_distance() {
        let mut camera = Camera {
            eye: [1., 0., 3., 1.],
            target: [1., 0., 23., 1.],
            near_margin: 4.,
            far_margin: 8.,
            ..Camera::zeroed()
        };
        let mut projection = IDENTITY;
        projection[2] = [0., 0., 8., 0.];
        projection[3] = [0., 2., 1., 1.];
        camera.depth(projection);
        assert_eq!([camera.near_depth, camera.far_depth], [38, 62]);
        camera.far_margin = -1.;
        camera.near_margin = 21.;
        camera.depth(projection);
        assert_eq!([camera.near_depth, camera.far_depth], [6, 0]);
        assert_eq!([camera.near_distance, camera.far_distance], [0., 28.]);
    }

    #[test]
    fn vertical_view_uses_negative_z_even_when_target_coincides() {
        let mut camera = Camera {
            eye: [0., 30000., 0., 1.],
            target: [0., 30001., 0., 1.],
            ..Camera::zeroed()
        };
        camera.aim();
        assert_eq!(camera.up, [0., 0., -1., 1.]);
        camera.target = camera.eye;
        camera.aim();
        assert_eq!(camera.up, [0., 0., -1., 1.]);
        assert_eq!(camera.forward, [0., 0., 0., 1.]);
        assert_eq!(matrix::reduce([[0.; 4]; 4]), IDENTITY);
    }
}
