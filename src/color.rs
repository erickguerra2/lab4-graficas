#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Color {
pub r: u8,
pub g: u8,
pub b: u8,
pub a: u8,
}


impl Color {
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self { Self { r, g, b, a } }
pub const fn rgb(r: u8, g: u8, b: u8) -> Self { Self { r, g, b, a: 255 } }
pub const fn black() -> Self { Self::rgb(0, 0, 0) }
pub const fn white() -> Self { Self::rgb(255, 255, 255) }


pub fn to_argb_u32(self) -> u32 {
((self.a as u32) << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
}
}