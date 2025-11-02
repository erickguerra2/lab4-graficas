use raylib::prelude::*;
use glam::{Vec3, Vec4, IVec2, Mat4};

mod color;
mod framebuffer;
mod line;
mod triangle;
mod vertex;
mod obj;
mod skybox;
mod texture;

use color::Color;
use framebuffer::Framebuffer;
use triangle::draw_triangle_fill;
use obj::load_obj;
use texture::TextureCPU;
use skybox::Skybox;

const WIDTH: i32 = 800;
const HEIGHT: i32 = 800;

fn fit_to_screen(positions: &[Vec3]) -> (Vec3, f32) {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for p in positions {
        min = min.min(*p);
        max = max.max(*p);
    }
    let size = max - min;
    let center = (max + min) * 0.5;
    let max_side = size.x.max(size.y).max(size.z);
    let scale = if max_side > 0.0 { 1.0 / max_side } else { 1.0 };
    (center, scale)
}

fn project_perspective(p: Vec3, fov: f32, aspect: f32, znear: f32, zfar: f32) -> Option<IVec2> {
    let persp = Mat4::perspective_rh_gl(fov, aspect, znear, zfar);
    let clip = persp * Vec4::new(p.x, p.y, p.z, 1.0);
    if clip.w.abs() < f32::EPSILON {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    if ndc.z < -1.0 || ndc.z > 1.0 {
        return None;
    }
    let sx = ((ndc.x + 1.0) * 0.5) * (WIDTH as f32);
    let sy = ((1.0 - ndc.y) * 0.5) * (HEIGHT as f32);
    Some(IVec2::new(sx.round() as i32, sy.round() as i32))
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH, HEIGHT)
        .title("Spacecraft Renderer ⚙️ Sombreado Suavizado")
        .build();

    rl.set_target_fps(60);

    // === Modelo ===
    let mesh = load_obj("model.obj").expect("No se pudo cargar el modelo");
    let (center, scale) = fit_to_screen(&mesh.positions);
    let posed: Vec<Vec3> = mesh.positions.iter().map(|p| (*p - center) * scale).collect();

    // === Normales por vértice ===
    let mut vertex_normals = vec![Vec3::ZERO; posed.len()];
    let mut counts = vec![0u32; posed.len()];

    for f in &mesh.faces {
        let v0 = posed[f[0]];
        let v1 = posed[f[1]];
        let v2 = posed[f[2]];
        let n = (v1 - v0).cross(v2 - v0).normalize();
        for &idx in f {
            vertex_normals[idx] += n;
            counts[idx] += 1;
        }
    }

    for i in 0..vertex_normals.len() {
        if counts[i] > 0 {
            vertex_normals[i] = (vertex_normals[i] / counts[i] as f32).normalize();
        }
    }

    let mut fb = Framebuffer::new(WIDTH as usize, HEIGHT as usize);

    // === Skybox ===
    let sky = Skybox::new(
        TextureCPU::from_image(&Image::load_image("assets/sky/nx.png").unwrap()).unwrap(),
        TextureCPU::from_image(&Image::load_image("assets/sky/px.png").unwrap()).unwrap(),
        TextureCPU::from_image(&Image::load_image("assets/sky/ny.png").unwrap()).unwrap(),
        TextureCPU::from_image(&Image::load_image("assets/sky/py.png").unwrap()).unwrap(),
        TextureCPU::from_image(&Image::load_image("assets/sky/nz.png").unwrap()).unwrap(),
        TextureCPU::from_image(&Image::load_image("assets/sky/pz.png").unwrap()).unwrap(),
    );

    // === Cámara ===
    let mut angle_x = 0.0_f32;
    let mut angle_y = 0.0_f32;
    let radius = 2.5;
    let fov = std::f32::consts::FRAC_PI_3;
    let aspect = WIDTH as f32 / HEIGHT as f32;
    let znear = 0.1;
    let zfar = 100.0;

    // === Luz solar fija ===
    let light_dir = Vec3::new(0.6, 0.7, 0.4).normalize();
    let light_color = Vec3::new(1.0, 0.8, 0.5);
    let base_color = Vec3::new(0.75, 0.78, 0.80); // gris metálico

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();
        if rl.is_key_down(KeyboardKey::KEY_A) { angle_y -= dt; }
        if rl.is_key_down(KeyboardKey::KEY_D) { angle_y += dt; }
        if rl.is_key_down(KeyboardKey::KEY_W) { angle_x -= dt; }
        if rl.is_key_down(KeyboardKey::KEY_S) { angle_x += dt; }

        let cam_pos = Vec3::new(
            radius * angle_y.cos() * angle_x.cos(),
            radius * angle_x.sin(),
            radius * angle_y.sin() * angle_x.cos(),
        );

        fb.clear(Color::black());

        // === Skybox ===
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let sx = (2.0 * x as f32 / WIDTH as f32) - 1.0;
                let sy = 1.0 - (2.0 * y as f32 / HEIGHT as f32);
                let dir = Vec3::new(sx, sy, -1.0).normalize();
                let color = sky.sample(dir);
                fb.put_pixel(x, y, Color::rgb(
                    (color.x * 255.0) as u8,
                    (color.y * 255.0) as u8,
                    (color.z * 255.0) as u8,
                ));
            }
        }

        // === View matrix ===
        let view = Mat4::look_at_rh(cam_pos, Vec3::ZERO, Vec3::Y);

        // === Dibujar modelo con Gouraud shading ===
        for f in &mesh.faces {
            let mut pts = Vec::<IVec2>::new();
            let mut intensities = Vec::<f32>::new();

            for &idx in f {
                let p = view.transform_point3(posed[idx]);
                let n = view.transform_vector3(vertex_normals[idx]).normalize();
                let intensity = n.dot(-light_dir).max(0.0);
                if let Some(proj) = project_perspective(p, fov, aspect, znear, zfar) {
                    pts.push(proj);
                    intensities.push(intensity);
                }
            }

            if pts.len() == 3 {
                // promedio de color por triángulo (suavizado)
                let avg_intensity = (intensities[0] + intensities[1] + intensities[2]) / 3.0;
                let lit = base_color * (0.3 + 0.7 * avg_intensity) * light_color;
                let r = (lit.x.clamp(0.0, 1.0) * 255.0) as u8;
                let g = (lit.y.clamp(0.0, 1.0) * 255.0) as u8;
                let b = (lit.z.clamp(0.0, 1.0) * 255.0) as u8;
                draw_triangle_fill(&mut fb, pts[0], pts[1], pts[2], Color::rgb(r, g, b));
            }
        }

        // === Mostrar framebuffer ===
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(raylib::color::Color::BLACK);

        for y in 0..fb.height {
            for x in 0..fb.width {
                let px = fb.color[y * fb.width + x];
                if px != 0 {
                    let r = ((px >> 16) & 0xFF) as u8;
                    let g = ((px >> 8) & 0xFF) as u8;
                    let b = (px & 0xFF) as u8;
                    d.draw_pixel(x as i32, y as i32, raylib::color::Color::new(r, g, b, 255));
                }
            }
        }

        if d.is_key_pressed(KeyboardKey::KEY_P) {
            fb.save_png("render.png");
            println!("✅ Captura guardada en render.png");
        }
    }
}
