use super::{Bounds, Group, Scene, Triangle, Vector, xyz};
use bytemuck::{Pod, pod_read_unaligned};
use glam::Vec3;
use tenchu_assets::{Result, darkness::collision::groups};

fn read<T: Pod>(data: &[u8], at: usize) -> Result<T> {
    Ok(pod_read_unaligned(
        data.get(at..)
            .and_then(|d| d.get(..size_of::<T>()))
            .ok_or("Truncated BOH record")?,
    ))
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Node {
    left: Branch,
    right: Branch,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Branch {
    bounds: Bounds,
    child: Child,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
enum Child {
    Leaf(Vec<usize>),
    Split(Box<Node>),
}

impl Scene {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self> {
        let mut remaining = bytes.len();
        let mut objects = Vec::new();
        for group in groups(bytes)? {
            remaining = remaining
                .checked_sub(group.faces.len())
                .ok_or("Excessive BOH faces")?;
            objects.push(Group {
                offset: group.offset as u32,
                disabled: group.flags & 0x10 != 0,
                bounds: Bounds {
                    min: xyz(read::<Vector>(group.header, 16)?),
                    max: xyz(read::<Vector>(group.header, 32)?),
                },
                sphere: read(group.header, 48)?,
                triangles: group
                    .faces
                    .chunks_exact(size_of::<Triangle>())
                    .map(pod_read_unaligned)
                    .collect(),
            });
        }
        let root = read::<u32>(bytes, 12)?;
        let tree = if root == 0 {
            None
        } else {
            let bounds = Bounds {
                min: Vec3::from_array(read(bytes, 20)?),
                max: Vec3::from_array(read(bytes, 32)?),
            };
            let mut parser = TreeReader {
                bytes,
                groups: objects.len(),
                remaining: bytes.len(),
            };
            Some(parser.node(root as usize, bounds, 0)?)
        };
        Ok(Self {
            groups: objects,
            tree,
        })
    }
}

struct TreeReader<'a> {
    bytes: &'a [u8],
    groups: usize,
    remaining: usize,
}

impl TreeReader<'_> {
    fn node(&mut self, at: usize, bounds: Bounds, depth: u8) -> Result<Node> {
        if depth >= 32 || self.remaining < 16 {
            return Err("Invalid BOH tree depth or cycle".into());
        }
        self.remaining -= 16;
        let [plane, left, right, flags] = read::<[u32; 4]>(self.bytes, at)?;
        let mut a = bounds;
        let mut b = bounds;
        let axis = match flags & 28 {
            4 => Some(0),
            8 => Some(1),
            16 => Some(2),
            _ => None,
        };
        if let Some(axis) = axis {
            a.max[axis] = f32::from_bits(plane);
            b.min[axis] = a.max[axis];
        }
        Ok(Node {
            left: self.branch(left as usize, a, flags & 1 != 0, depth + 1)?,
            right: self.branch(right as usize, b, flags & 2 != 0, depth + 1)?,
        })
    }

    fn branch(&mut self, at: usize, bounds: Bounds, leaf: bool, depth: u8) -> Result<Branch> {
        let child = if leaf {
            let count = read::<u16>(self.bytes, at)? as usize;
            self.remaining = self
                .remaining
                .checked_sub(count * 2)
                .ok_or("Excessive BOH leaf list")?;
            let mut indices = Vec::with_capacity(count);
            for i in 0..count {
                let index = read::<u16>(self.bytes, at + 2 + i * 2)? as usize;
                if index >= self.groups {
                    return Err("Invalid BOH leaf index".into());
                }
                indices.push(index);
            }
            Child::Leaf(indices)
        } else {
            Child::Split(Box::new(self.node(at, bounds, depth)?))
        };
        Ok(Branch { bounds, child })
    }
}

impl Node {
    /// Test the left leaf immediately. Defer a left subtree until after
    /// the right branch. The visited mask never fits in the flags byte.
    pub(super) fn walk(
        &self,
        bounds: Bounds,
        visit: &mut impl FnMut(&[usize], bool) -> bool,
    ) -> bool {
        let mut deferred = None;
        if bounds.overlaps(self.left.bounds) {
            match &self.left.child {
                Child::Leaf(indices) => {
                    if visit(indices, false) {
                        return true;
                    }
                }
                Child::Split(node) => deferred = Some(node),
            }
        }
        if bounds.overlaps(self.right.bounds) {
            let stop = match &self.right.child {
                Child::Leaf(indices) => visit(indices, true),
                Child::Split(node) => node.walk(bounds, visit),
            };
            if stop {
                return true;
            }
        }
        deferred.is_some_and(|node| node.walk(bounds, visit))
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) enum Loading {
    #[default]
    Ready,
    Start(u32),
    Pending(u32),
    Tree,
}

impl super::Stage {
    pub(crate) fn load(&mut self, size: u32) {
        self.loading = Loading::Start(size);
    }

    pub(super) fn load_step(
        &mut self,
        ram: &mut crate::host::Memory<'_>,
        [base, ready, table, count]: [u32; 4],
    ) -> Result<u32> {
        match self.loading {
            Loading::Start(size) => {
                self.loading = Loading::Pending(size);
                return Ok(1);
            }
            Loading::Pending(size) if ready != 0 => {
                let data = ram.bytes(base, size as usize)?;
                let scene = Scene::parse(&data)?;
                // Prop tasks reference raw group headers by address. The
                // Rust tree and its leaf indices need no relocation.
                let start = base + read::<u32>(&data, 4)?;
                ram.write(table, bytemuck::bytes_of(&start))?;
                ram.write(count, bytemuck::bytes_of(&(scene.groups.len() as u16)))?;
                for (i, group) in scene.groups.iter().enumerate() {
                    ram.write(
                        start + i as u32 * 4,
                        bytemuck::bytes_of(&(base + group.offset)),
                    )?;
                }
                self.scene = scene.into();
                self.base = base;
                self.loading = Loading::Tree;
            }
            Loading::Pending(_) => {}
            Loading::Tree => self.loading = Loading::Ready,
            Loading::Ready => return Ok(2),
        }
        Ok(0)
    }
}
