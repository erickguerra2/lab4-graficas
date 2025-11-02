use crate::{color::Color, framebuffer::Framebuffer};


pub fn draw_line(fb: &mut Framebuffer, mut x0: i32, mut y0: i32, mut x1: i32, mut y1: i32, c: Color) {
let steep = (y1 - y0).abs() > (x1 - x0).abs();
if steep { std::mem::swap(&mut x0, &mut y0); std::mem::swap(&mut x1, &mut y1); }
if x0 > x1 { std::mem::swap(&mut x0, &mut x1); std::mem::swap(&mut y0, &mut y1); }


let dx = x1 - x0;
let dy = (y1 - y0).abs();
let mut error = dx / 2;
let ystep = if y0 < y1 { 1 } else { -1 };
let mut y = y0;


for x in x0..=x1 {
if steep { fb.put_pixel(y, x, c); } else { fb.put_pixel(x, y, c); }
error -= dy;
if error < 0 { y += ystep; error += dx; }
}
}