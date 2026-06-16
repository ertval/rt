
mod models;
mod vec3;
mod ray;
mod camera;
mod color;
mod objects;
mod light;
mod scene;
mod renderer;

use crate::models::{Camera, Vec3, Color, Sphere, Scene, Renderer, Light};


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

    let light = Light::new(Vec3::new(-10.0, 10.0, 5.0), 1.0);
    scene.add_light(light);

    let renderer = Renderer::new(camera, scene);
    renderer.render();
}