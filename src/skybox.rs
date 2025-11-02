use raylib::prelude::*;
use glam::Vec3;
use crate::texture::TextureCPU;

pub struct Skybox {
    pub nx: TextureCPU,
    pub px: TextureCPU,
    pub ny: TextureCPU,
    pub py: TextureCPU,
    pub nz: TextureCPU,
    pub pz: TextureCPU,
}

impl Skybox {
    pub fn new(nx: TextureCPU, px: TextureCPU, ny: TextureCPU, py: TextureCPU, nz: TextureCPU, pz: TextureCPU) -> Self {
        Self { nx, px, ny, py, nz, pz }
    }

    pub fn sample(&self, dir: Vec3) -> Vec3 {
        let abs = dir.abs();
        let (major_axis, face, u, v) = if abs.x > abs.y && abs.x > abs.z {
            if dir.x > 0.0 { ("x+", &self.px, -dir.z/abs.x, dir.y/abs.x) }
            else            { ("x-", &self.nx,  dir.z/abs.x, dir.y/abs.x) }
        } else if abs.y > abs.z {
            if dir.y > 0.0 { ("y+", &self.py, dir.x/abs.y, -dir.z/abs.y) }
            else            { ("y-", &self.ny, dir.x/abs.y, dir.z/abs.y) }
        } else {
            if dir.z > 0.0 { ("z+", &self.pz, dir.x/abs.z, dir.y/abs.z) }
            else            { ("z-", &self.nz, -dir.x/abs.z, dir.y/abs.z) }
        };

        let u = 0.5 * (u + 1.0);
        let v = 0.5 * (v + 1.0);
        face.sample(u, v)
    }
}
