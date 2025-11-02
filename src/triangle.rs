use glam::{IVec2, Vec2};
use crate::{color::Color, framebuffer::Framebuffer, line::draw_line};


#[inline]
fn edge(a: Vec2, b: Vec2, p: Vec2) -> f32 { (p.x - a.x)*(b.y - a.y) - (p.y - a.y)*(b.x - a.x) }


pub fn draw_triangle_wire(fb: &mut Framebuffer, a: IVec2, b: IVec2, c: IVec2, col: Color) {
draw_line(fb, a.x, a.y, b.x, b.y, col);
draw_line(fb, b.x, b.y, c.x, c.y, col);
draw_line(fb, c.x, c.y, a.x, a.y, col);
}


pub fn draw_triangle_fill(fb: &mut Framebuffer, a: IVec2, b: IVec2, c: IVec2, col: Color) {
let (a2, b2, c2) = (a.as_vec2(), b.as_vec2(), c.as_vec2());
let min_x = a.x.min(b.x).min(c.x).max(0) as i32;
let max_x = a.x.max(b.x).max(c.x).min(fb.width as i32 - 1) as i32;
let min_y = a.y.min(b.y).min(c.y).max(0) as i32;
let max_y = a.y.max(b.y).max(c.y).min(fb.height as i32 - 1) as i32;


let area = edge(a2, b2, c2);
if area == 0.0 { return; }
let (w0s, w1s, w2s) = (b2 - a2, c2 - b2, a2 - c2);


for y in min_y..=max_y {
for x in min_x..=max_x {
let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
let w0 = edge(b2, c2, p);
let w1 = edge(c2, a2, p);
let w2 = edge(a2, b2, p);


// incluir el borde superior/izquierdo
if (w0 > 0.0 || (w0 == 0.0 && (w0s.y > 0.0 || (w0s.y == 0.0 && w0s.x < 0.0)))) &&
(w1 > 0.0 || (w1 == 0.0 && (w1s.y > 0.0 || (w1s.y == 0.0 && w1s.x < 0.0)))) &&
(w2 > 0.0 || (w2 == 0.0 && (w2s.y > 0.0 || (w2s.y == 0.0 && w2s.x < 0.0)))) {
fb.put_pixel(x, y, col);
}
}
}
}