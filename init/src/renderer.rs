use crate::models::{Camera, Scene, Renderer, Color, Ray, EPSILON};
impl Renderer {
    pub fn new(camera:Camera, scene:Scene) -> Self{
        Self{
            camera,
            scene,  
        }
    }

    pub fn trace_ray(&self, ray: &Ray) -> Color {
        if self.scene.lights.is_empty() {
            return Color::new(0, 0, 0);
        }

        if let Some(hit) = self.scene.closest_hit(ray) {
            let ambient = 0.1;
            let mut total_diffuse = 0.0;

            for light in &self.scene.lights {
                let light_vec = light.position - hit.point;
                let light_distance = light_vec.length();
                if light_distance < EPSILON {
                    continue;
                }
                let light_dir = light_vec.normalize();

                // Trace shadow ray
                let shadow_origin = hit.point + hit.normal * EPSILON;
                let shadow_ray = Ray::new(shadow_origin, light_dir);
                let mut occluded = false;

                for object in &self.scene.objects {
                    if let Some(shadow_hit) = object.intersect(&shadow_ray) {
                        if shadow_hit.distance < light_distance {
                            occluded = true;
                            break;
                        }
                    }
                }

                if !occluded {
                    let diffuse = (hit.normal.dot(&light_dir) * light.brightness).max(0.0);
                    total_diffuse += diffuse;
                }
            }

            let brightness = (ambient + total_diffuse).clamp(0.0, 1.0);
            hit.color.brightness(brightness)
        } else {
            Color::new(0, 0, 0)
        }
    }

    pub fn render(&self) {
        println!("P3");
        println!("{} {}", self.camera.image_width, self.camera.image_height);
        println!("255");

        for y in 0..self.camera.image_height {
            for x in 0..self.camera.image_width {
                let ray = self.camera.get_ray(x as u32, y as u32);
                let color = self.trace_ray(&ray);

                println!("{} {} {}", color.r, color.g, color.b);
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Vec3;
    #[test]
    fn test_renderer_new() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            800.0 / 600.0,
            800,
            600,
        );
        let scene = Scene::new();
        let renderer = Renderer::new(camera, scene);
        assert_eq!(renderer.camera.image_width, 800);
        assert_eq!(renderer.camera.image_height, 600);
    }

    #[test]
    fn test_renderer_trace_ray() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            800.0 / 600.0,
            800,
            600,
        );
        let scene = Scene::new();
        let renderer = Renderer::new(camera, scene);
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let color = renderer.trace_ray(&ray);
        assert_eq!(color.r, 0);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
    }

    #[test]
    fn test_renderer_render() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            800.0 / 600.0,
            800,
            600,
        );
        let scene = Scene::new();
        let renderer = Renderer::new(camera, scene);
        renderer.render();
    }

    #[test]
    fn test_renderer_shadows() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            1.0,
            10,
            10,
        );
        let mut scene = Scene::new();
        
        // Sphere in the middle
        let sphere = crate::models::Sphere::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color::new(255, 0, 0),
        );
        scene.add_object(Box::new(sphere));

        // Plane below
        let plane = crate::models::Plane::new(
            Vec3::new(0.0, -2.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Color::new(255, 255, 255),
        );
        let plane_color = plane.color;
        scene.add_object(Box::new(plane));

        // Light at (0, 5, -5) directly above the sphere
        let light = crate::models::Light::new(Vec3::new(0.0, 5.0, -5.0), 1.0);
        scene.add_light(light);

        let renderer = Renderer::new(camera, scene);

        // Ray hitting the plane directly under the sphere (which should be in shadow).
        let ray_shadowed = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, -2.0, -5.0).normalize(),
        );

        let color_shadowed = renderer.trace_ray(&ray_shadowed);
        let expected_shadowed = (plane_color.r as f64 * 0.1).round() as u8;
        assert_eq!(color_shadowed.r, expected_shadowed);

        // Ray hitting the plane at a point not shadowed: e.g., (2.0, -2.0, -5.0).
        let ray_unshadowed = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, -2.0, -5.0).normalize(),
        );
        let color_unshadowed = renderer.trace_ray(&ray_unshadowed);
        // Should be brighter than ambient
        assert!(color_unshadowed.r > expected_shadowed);
    }

    #[test]
    fn test_renderer_diagonal_shadows() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            1.0,
            10,
            10,
        );
        let mut scene = Scene::new();
        
        let sphere = crate::models::Sphere::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color::new(255, 0, 0),
        );
        scene.add_object(Box::new(sphere));

        let plane = crate::models::Plane::new(
            Vec3::new(0.0, -2.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Color::new(255, 255, 255),
        );
        let plane_color = plane.color;
        scene.add_object(Box::new(plane));

        // Light at (-5, 5, -5) diagonally above the sphere
        let light = crate::models::Light::new(Vec3::new(-5.0, 5.0, -5.0), 1.0);
        scene.add_light(light);

        let renderer = Renderer::new(camera, scene);

        // Ray hitting the plane at (2, -2, -5), which is in the diagonal shadow cast by the sphere.
        let ray_shadowed = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, -2.0, -5.0).normalize(),
        );

        let color_shadowed = renderer.trace_ray(&ray_shadowed);
        let expected_shadowed = (plane_color.r as f64 * 0.1).round() as u8;
        assert_eq!(color_shadowed.r, expected_shadowed);

        // Ray hitting the plane at (0, -2, -5) is not shadowed (since light is to the left, shadow is cast to the right).
        let ray_unshadowed = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, -2.0, -5.0).normalize(),
        );
        let color_unshadowed = renderer.trace_ray(&ray_unshadowed);
        assert!(color_unshadowed.r > expected_shadowed);
    }

    #[test]
    fn test_renderer_multi_object_shadows() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            1.0,
            10,
            10,
        );
        let mut scene = Scene::new();
        
        // Sphere 1 in the middle
        let sphere1 = crate::models::Sphere::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color::new(255, 0, 0),
        );
        scene.add_object(Box::new(sphere1));

        // Sphere 2 higher up
        let sphere2 = crate::models::Sphere::new(
            Vec3::new(0.0, 2.0, -5.0),
            1.0,
            Color::new(0, 255, 0),
        );
        scene.add_object(Box::new(sphere2));

        // Plane below
        let plane = crate::models::Plane::new(
            Vec3::new(0.0, -2.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Color::new(255, 255, 255),
        );
        let plane_color = plane.color;
        scene.add_object(Box::new(plane));

        // Light at (0, 5, -5) directly above both spheres
        let light = crate::models::Light::new(Vec3::new(0.0, 5.0, -5.0), 1.0);
        scene.add_light(light);

        let renderer = Renderer::new(camera, scene);

        // Ray hitting the plane directly under the spheres (should be in shadow).
        let ray_shadowed = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, -2.0, -5.0).normalize(),
        );

        let color_shadowed = renderer.trace_ray(&ray_shadowed);
        let expected_shadowed = (plane_color.r as f64 * 0.1).round() as u8;
        assert_eq!(color_shadowed.r, expected_shadowed);
    }
}
