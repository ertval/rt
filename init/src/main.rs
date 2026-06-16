
mod models;
mod vec3;
mod ray;
mod camera;
mod color;
mod objects;
mod light;
mod scene;

use crate::models::{Camera, Vec3, Color, Sphere, Scene};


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

    let mut scene = Scene::new();
    scene.add_object(Box::new(sphere));

   println!("P3");
   println!("{} {}", camera.image_width, camera.image_height);
   println!("255");

    for y in 0..camera.image_height {
        for x in 0..camera.image_width {
            let ray = camera.get_ray(x, y);

            let color = scene.closest_hit(&ray).map(|hit| hit.color).unwrap_or(Color::new(0, 0, 0));

            println!("{} {} {}", color.r, color.g, color.b);
        }
    }
}