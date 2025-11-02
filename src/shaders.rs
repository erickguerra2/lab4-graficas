use glam::{IVec2, Vec3};
use crate::color::Color;


pub struct Uniforms {
pub color: Color,
pub light_dir: Vec3, // no se usa en el primer ejercicio, pero queda listo
}


impl Default for Uniforms {
fn default() -> Self {
Self { color: Color::rgb(255, 255, 0), light_dir: Vec3::new(0.0, 0.0, -1.0) }
}
}


pub struct Varyings {
pub a: IVec2,
pub b: IVec2,
pub c: IVec2,
}