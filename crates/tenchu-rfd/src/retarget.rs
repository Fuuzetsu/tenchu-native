//! Pose conversion shared by source-scene choreography and optional movesets.
//! The destination keeps its own bone lengths and inverse-bind hierarchy.
use glam::{Mat3, Mat4, Quat, Vec3};
use tenchu_assets::darkness::{
    characters,
    motions::{Frame, Rig},
};

pub fn world_transforms(rig: &Rig, frame: &Frame) -> [Mat4; 31] {
    fn visit(i: usize, rig: &Rig, frame: &Frame, out: &mut [Option<Mat4>; 31]) -> Mat4 {
        if let Some(matrix) = out[i] {
            return matrix;
        }
        let parent = rig.parents[i].map_or(Mat4::IDENTITY, |p| visit(p, rig, frame, out));
        let matrix = parent
            * Mat4::from_rotation_translation(
                Quat::from_array(frame.rotations[i]).normalize(),
                Vec3::from(frame.translations[i]),
            );
        out[i] = Some(matrix);
        matrix
    }
    let mut out = [None; 31];
    std::array::from_fn(|i| visit(i, rig, frame, &mut out))
}

pub fn local_rotations(rig: &Rig, frame: &Frame, pose: [Quat; 15]) -> [[i16; 4]; 31] {
    let native = world_transforms(rig, frame).map(|world| Quat::from_mat4(&world).normalize());
    let globals: [Quat; 31] = std::array::from_fn(|joint| {
        // S4 pelvis/spine branches and their intermediate joints follow the
        // same source part; retaining an old clavicle mixes different poses.
        let mut link = Some(joint);
        while let Some(j) = link {
            let owner = if j == 1 {
                Some(0)
            } else {
                characters::PSX_JOINTS
                    .iter()
                    .position(|&anchor| anchor == j)
            };
            if let Some(i) = owner {
                let bind = Mat4::from_cols_array(&rig.inverse_bind[joint]);
                return pose[i]
                    * Quat::from_mat3(&Mat3::from_rotation_z(characters::psx_rest_angle(i)))
                    * Quat::from_mat4(&bind).normalize().conjugate();
            }
            link = rig.parents[j];
        }
        native[joint]
    });
    std::array::from_fn(|joint| {
        let parent = rig.parents[joint].map_or(Quat::IDENTITY, |j| globals[j]);
        let [x, y, z, w] = (parent.conjugate() * globals[joint]).normalize().to_array();
        [-x, y, -z, w].map(|v| (v * 30000.).round() as i16)
    })
}
