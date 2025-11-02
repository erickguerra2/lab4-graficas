use raylib::prelude::*;
use glam::Vec3;

pub struct TextureCPU {
    pub width: u32,
    pub height: u32,
    pub data: Vec<Vec3>,
}

impl TextureCPU {
    pub fn from_image(img: &Image) -> Option<Self> {
        let width = img.width() as u32;
        let height = img.height() as u32;
        let width = img.width() as u32;
        let height = img.height() as u32;
        let pixel_count = (width * height) as usize;
        let raw = unsafe { img.data() as *const Color };
        let pixels = unsafe { std::slice::from_raw_parts(raw, pixel_count) };
        let data = pixels.iter().map(|p| Vec3::new(p.r as f32 / 255.0, p.g as f32 / 255.0, p.b as f32 / 255.0)).collect();
        Some(Self { width, height, data })
    }

    pub fn sample(&self, u: f32, v: f32) -> Vec3 {
        let x = ((u.clamp(0.0, 1.0)) * (self.width - 1) as f32) as usize;
        let y = ((v.clamp(0.0, 1.0)) * (self.height - 1) as f32) as usize;
        self.data[y * self.width as usize + x]
    }
}
