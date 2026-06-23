
mod models;
mod vec3;
mod ray;
mod camera;
mod color;
mod objects;
mod light;
mod scene;
mod renderer;

use crate::models::{Camera, Vec3, Color, Sphere, Plane, Cube, Cylinder, Scene, Renderer, Light};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run <scene_number> [width] [height]");
        std::process::exit(1);
    }

    let scene_num: u32 = args[1].parse().unwrap_or_else(|_| {
        eprintln!("Scene number must be an integer");
        std::process::exit(1);
    });

    let mut width = 800;
    let mut height = 600;

    if args.len() >= 3 {
        width = args[2].parse().unwrap_or_else(|_| {
            eprintln!("Width must be an integer");
            std::process::exit(1);
        });
    }
    if args.len() >= 4 {
        height = args[3].parse().unwrap_or_else(|_| {
            eprintln!("Height must be an integer");
            std::process::exit(1);
        });
    }

    let aspect_ratio = width as f64 / height as f64;
    let mut scene = Scene::new();

    let camera = match scene_num {
        1 => {
            let sphere = Sphere::new(
                Vec3::new(0.0, 0.0, -5.0),
                1.0,
                Color::new(255, 0, 0),
            );
            scene.add_object(Box::new(sphere));

            let light = Light::new(Vec3::new(-10.0, 10.0, 5.0), 1.0);
            scene.add_light(light);

            Camera::new(
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 1.0, 0.0),
                90.0,
                aspect_ratio,
                width,
                height,
            )
        }
        2 => {
            let plane = Plane::new(
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Color::new(160, 160, 160),
            );
            let cube = Cube::new(
                Vec3::new(0.0, -0.2, -5.0),
                0.8,
                Color::new(0, 100, 255),
            );
            scene.add_object(Box::new(plane));
            scene.add_object(Box::new(cube));

            let light = Light::new(Vec3::new(-10.0, 10.0, 5.0), 0.6);
            scene.add_light(light);

            Camera::new(
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 1.0, 0.0),
                90.0,
                aspect_ratio,
                width,
                height,
            )
        }
        3 => {
            let sphere = Sphere::new(
                Vec3::new(-2.0, 0.0, -5.0),
                1.0,
                Color::new(255, 0, 0),
            );
            let cube = Cube::new(
                Vec3::new(2.0, 0.0, -5.0),
                0.8,
                Color::new(50, 100, 255),
            );
            let cylinder = Cylinder::new(
                Vec3::new(0.0, -0.5, -7.0),
                0.5,
                2.0,
                Color::new(0, 200, 0),
            );
            let plane = Plane::new(
                Vec3::new(0.0, -1.5, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Color::new(128, 128, 128),
            );
            scene.add_object(Box::new(sphere));
            scene.add_object(Box::new(cube));
            scene.add_object(Box::new(cylinder));
            scene.add_object(Box::new(plane));

            let light = Light::new(Vec3::new(-10.0, 10.0, 5.0), 0.8);
            scene.add_light(light);

            Camera::new(
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 1.0, 0.0),
                90.0,
                aspect_ratio,
                width,
                height,
            )
        }
        4 => {
            let sphere = Sphere::new(
                Vec3::new(-2.0, 0.0, -5.0),
                1.0,
                Color::new(255, 0, 0),
            );
            let cube = Cube::new(
                Vec3::new(2.0, 0.0, -5.0),
                0.8,
                Color::new(50, 100, 255),
            );
            let cylinder = Cylinder::new(
                Vec3::new(0.0, -0.5, -7.0),
                0.5,
                2.0,
                Color::new(0, 200, 0),
            );
            let plane = Plane::new(
                Vec3::new(0.0, -1.5, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Color::new(128, 128, 128),
            );
            scene.add_object(Box::new(sphere));
            scene.add_object(Box::new(cube));
            scene.add_object(Box::new(cylinder));
            scene.add_object(Box::new(plane));

            let light = Light::new(Vec3::new(-10.0, 10.0, 5.0), 0.8);
            scene.add_light(light);

            let cam_pos = Vec3::new(2.0, 1.0, 0.0);
            let cam_target = Vec3::new(0.0, 0.0, -5.0);
            let cam_dir = (cam_target - cam_pos).normalize();

            Camera::new(
                cam_pos,
                cam_dir,
                Vec3::new(0.0, 1.0, 0.0),
                90.0,
                aspect_ratio,
                width,
                height,
            )
        }
        _ => {
            eprintln!("Invalid scene number: must be 1, 2, 3, or 4");
            std::process::exit(1);
        }
    };

    let renderer = Renderer::new(camera, scene);
    renderer.render();
}