use crate::color::Color;

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub color: Vec<u32>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, color: vec![0; width * height] }
    }

    pub fn clear(&mut self, c: Color) {
        let px = c.to_argb_u32();
        self.color.fill(px);
    }

    pub fn put_pixel(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 { return; }
        let (x, y) = (x as usize, y as usize);
        if x >= self.width || y >= self.height { return; }
        let idx = y * self.width + x;
        self.color[idx] = c.to_argb_u32();
    }

    pub fn as_bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.color.as_ptr() as *const u8, self.color.len() * 4) }
    }

    pub fn save_png(&self, path: &str) {
        use image::{Rgba, RgbaImage};
        let mut img = RgbaImage::new(self.width as u32, self.height as u32);
        for y in 0..self.height {
            for x in 0..self.width {
                let px = self.color[y * self.width + x];
                let r = ((px >> 16) & 0xFF) as u8;
                let g = ((px >> 8) & 0xFF) as u8;
                let b = (px & 0xFF) as u8;
                img.put_pixel(x as u32, y as u32, Rgba([r, g, b, 255]));
            }
        }
        img.save(path).unwrap();
    }
}
