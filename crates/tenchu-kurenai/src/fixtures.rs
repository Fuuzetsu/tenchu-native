use glam::Vec3;
use tenchu_assets::kurenai::{
    GroundBank,
    collision::{Face, Group, Sphere},
};

pub(crate) fn grid(heights: [f32; 4]) -> GroundBank {
    let mut bytes = vec![0; 64];
    bytes[..10].copy_from_slice(b"THIT\x01\0\x01\0\x01\0");
    bytes[24..28].copy_from_slice(&20f32.to_le_bytes());
    bytes[28..32].copy_from_slice(&100f32.to_le_bytes());
    bytes[36..40].copy_from_slice(&(-200f32).to_le_bytes());
    bytes[48] = 64;
    bytes[52] = 72;
    bytes[56] = 76;
    bytes.extend([2, 0, 0, 0, 3, 0, 1, 0]);
    bytes.extend([5, 6, 255, 8]);
    for index in [1, 3, 0, 2] {
        bytes.extend(heights[index].to_le_bytes());
    }
    assert!(GroundBank::parse(&bytes[..bytes.len() - 1]).is_err());
    GroundBank::parse(&bytes).unwrap()
}

pub(crate) fn wall(distance: f32) -> Group {
    let sphere = Sphere {
        center: [0.0, 0.0, distance],
        radius: 200.0,
    };
    let face = Face {
        vertices: [
            [-100.0, -100.0, distance],
            [100.0, -100.0, distance],
            [0.0, 100.0, distance],
        ],
        flags: 0x40020,
        plane_offset: -distance,
        normal_squared: 1.0,
        normal: Vec3::Z.to_array(),
        sphere,
    };
    Group {
        flags: 0,
        object: 0,
        index: 0,
        minimum: [-100.0, -100.0, distance],
        maximum: [100.0, 100.0, distance],
        sphere,
        origin: [0.0; 3],
        faces: vec![face, face],
    }
}
