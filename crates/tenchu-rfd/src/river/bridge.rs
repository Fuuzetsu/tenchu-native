use super::{Kind, River, Rivers};
use crate::{
    effects::Frame,
    host::{Memory, op},
    pool::Pool,
    tasks::{Spec, Tasks},
};
use tenchu_assets::Result;

impl Rivers {
    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        command: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match command {
            op::StartRiver => {
                let [update, alternate, cut] = ram.read::<[u32; 3]>(b)?;
                let (kind, size) = match a {
                    0 => (Kind::Fall, 72632),
                    1 => (Kind::River, 39476),
                    2 => (Kind::Lip, 1388),
                    3 => (Kind::Edge, 7220),
                    _ => return Err("Unknown RFD river mesh".into()),
                };
                let id = tasks.schedule(
                    ram,
                    pool,
                    Spec {
                        callback: update,
                        alternate,
                        priority: 23000,
                        size,
                        label: *b"St26",
                        group: 17,
                    },
                )?;
                self.tasks.insert(id, River::new(kind, cut as i16));
                if kind == Kind::River {
                    let points: [[f32; 4]; 8] = [
                        [8600., -70., -10050., 1.],
                        [8529., -70., -10140., 1.],
                        [8555., -70., -10452., 1.],
                        [8612., -70., -9810., 1.],
                        [8672., -70., -8371., 1.],
                        [8495., -70., -7680., 1.],
                        [8421., -70., -7581., 1.],
                        [8532., -70., -7566., 1.],
                    ];
                    ram.write(c, bytemuck::cast_slice(&points))?;
                }
            }
            op::River => {
                let Some(river) = self.tasks.get_mut(&a) else {
                    return Ok(1);
                };
                if c & 1 != 0 {
                    river.tick();
                }
                if c & 2 != 0 || (river.kind == Kind::Fall && river.cut != d as i16) {
                    self.tasks.remove(&a);
                    return Ok(1);
                }
                if c & 4 == 0 || river.kind == Kind::Fall {
                    let frame: Frame = ram.read(b)?;
                    // The meshes ignore the screen argument. Both submissions
                    // in split screen use the first camera and its queue.
                    let mut view = frame.view(ram, 0)?;
                    river.draw(&mut view, frame.transformed);
                    if view.split {
                        river.draw(&mut view, frame.transformed);
                    }
                    frame.append(ram, &view)?;
                }
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}
