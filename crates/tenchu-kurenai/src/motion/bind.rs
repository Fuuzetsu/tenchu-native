use super::{BONES, Mat4, Model, Rig, Vec3, orientation, product};
use tenchu_assets::kurenai::motion::Clip;

// AGE_InvMatPS2 reduces the in-memory rows, including the right half for a
// singular matrix. Preserve the pivot search order and explicit float steps.
pub(crate) fn inverse(input: Mat4) -> Mat4 {
    let mut work = [[0.; 8]; 4];
    for (i, (row, src)) in work.iter_mut().zip(input.to_cols_array_2d()).enumerate() {
        row[..4].copy_from_slice(&src);
        row[4 + i] = 1.;
    }
    let mut pivots = [None; 4];
    let mut col = 0;
    for (r, pivot) in pivots.iter_mut().enumerate() {
        let index = loop {
            let mut index = r;
            let mut maximum = work[r][col].abs();
            for (i, row) in work.iter().enumerate().skip(r + 1) {
                if row[col].abs() > maximum {
                    index = i;
                    maximum = row[col].abs();
                }
            }
            if maximum == 0. && col < 2 {
                col += 1;
            } else {
                break (maximum > 0.).then_some(index);
            }
        };
        let Some(index) = index else {
            break;
        };
        *pivot = Some(col);
        work.swap(r, index);
        let scale = 1. / work[r][col];
        for x in &mut work[r] {
            *x *= scale;
        }
        work[r][col] = 1.;
        let from = work[r];
        for row in &mut work[r + 1..] {
            eliminate(row, from, col);
        }
        col += 1;
    }
    for r in (1..4).rev() {
        if let Some(col) = pivots[r] {
            let from = work[r];
            for row in &mut work[..r] {
                eliminate(row, from, col);
            }
        }
    }
    Mat4::from_cols_array_2d(&work.map(|row| [row[4], row[5], row[6], row[7]]))
}

fn eliminate(row: &mut [f32; 8], from: [f32; 8], col: usize) {
    let factor = -row[col];
    for (x, value) in row.iter_mut().zip(from) {
        *x += factor * value;
    }
    row[col] = 0.;
}

impl Model {
    pub(crate) fn select_bind_anchored(
        &mut self,
        rig: &Rig,
        previous: &Clip,
        position: Vec3,
    ) -> f32 {
        self.flags = (self.flags & !super::BLENDING) | super::BIND;
        let height = self.bone_position(1).y;
        self.angles = self.rotation;
        self.translation = position;
        if self.flags & super::FINISHED != 0 {
            self.execute(previous, false, false);
        } else {
            self.matrix = orientation(self.angles, self.translation);
            if !self.bind_ready {
                for (bone, matrix) in self.bones.iter_mut().zip(&rig.bind) {
                    bone.local = inverse(Mat4::from_cols_array(matrix));
                    bone.world = product(self.matrix, bone.local);
                }
                for i in 0..BONES {
                    let parent = self.bones[i]
                        .parent
                        .map_or(self.matrix, |p| self.bones[p].world);
                    self.bones[i].local = product(inverse(parent), self.bones[i].local);
                }
                self.bind_ready = true;
            }
            self.bind_pose();
        }
        self.anchor_height(height, 1)
    }

    pub(super) fn bind_pose(&mut self) {
        for index in [27, 28] {
            let source = self.bones[index - 17];
            let b = &mut self.bones[index];
            b.local = source.local;
            b.world = source.world;
            b.from = source.from;
            b.to = source.to;
        }
        self.update(BONES);
        self.position = self.bone_position(0);
        self.flags &= !0x80;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pivots_and_singular_right_half() {
        let m = Mat4::from_cols_array_2d(&[
            [0., 2., 0., 0.],
            [1., 0., 0., 0.],
            [0., 0., 4., 0.],
            [2., 4., 8., 1.],
        ]);
        assert_eq!(product(m, inverse(m)), Mat4::IDENTITY);
        assert_eq!(inverse(Mat4::ZERO), Mat4::IDENTITY);
    }
}
