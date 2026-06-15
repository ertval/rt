
mod models;
mod vec3;
mod ray;
mod camera;
mod objects;

use crate::models::{Camera, Vec3, Color, Sphere, Object};

fn main() {
    let camera = Camera::new(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, 1.0, 0.0),
        90.0,
        800.0 / 600.0,
        800,
        600,
    );

    let sphere = Sphere::new(
        Vec3::new(0.0, 0.0, -5.0),
        1.0,
        Color { r: 255, g: 0, b: 0 },
    );

   println!("P3");
   println!("{} {}", camera.image_width, camera.image_height);
   println!("255");

    for y in 0..camera.image_height {
        for x in 0..camera.image_width {
            let ray = camera.get_ray(x, y);

            let color = sphere.intersect(&ray)
                .map(|hit| hit.color)
                .unwrap_or(Color { r: 0, g: 0, b: 0 });

            println!("{} {} {}", color.r, color.g, color.b);
        }
    }
}