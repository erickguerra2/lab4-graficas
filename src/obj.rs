use std::{fs::File, io::{BufRead, BufReader}};
use glam::Vec3;


pub struct Mesh {
pub positions: Vec<Vec3>,
pub faces: Vec<[usize; 3]>, // índices 0-based
}


pub fn load_obj(path: &str) -> std::io::Result<Mesh> {
let file = File::open(path)?;
let reader = BufReader::new(file);


let mut positions = Vec::new();
let mut faces = Vec::new();


for line in reader.lines() {
let line = line?;
if line.is_empty() { continue; }
let mut it = line.split_whitespace();
match it.next() {
Some("v") => {
let x: f32 = it.next().unwrap_or("0").parse().unwrap_or(0.0);
let y: f32 = it.next().unwrap_or("0").parse().unwrap_or(0.0);
let z: f32 = it.next().unwrap_or("0").parse().unwrap_or(0.0);
positions.push(Vec3::new(x, y, z));
}
Some("f") => {
// triángulos; tomar solo el índice de posición antes de '/'
let mut idx = [0usize; 3];
for k in 0..3 {
if let Some(tok) = it.next() {
let first = tok.split('/').next().unwrap_or("0");
let i1: isize = first.parse().unwrap_or(0);
// OBJ es 1-based y permite índices negativos (desde el final)
let final_idx = if i1 < 0 {
(positions.len() as isize + i1) as usize
} else {
(i1 as usize).saturating_sub(1)
};
idx[k] = final_idx;
}
}
faces.push(idx);
}
_ => {}
}
}


Ok(Mesh { positions, faces })
}