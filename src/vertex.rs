use glam::Vec3;


#[derive(Copy, Clone, Debug, Default)]
pub struct Vertex {
pub pos: Vec3,
}


impl Vertex {
pub fn new(x: f32, y: f32, z: f32) -> Self { Self { pos: Vec3::new(x, y, z) } }
}