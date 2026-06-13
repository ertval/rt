use crate::models::{Camera, Ray, Vec3};

impl Camera {
    pub fn new(
        position: Vec3,
        direction: Vec3,
        v_up: Vec3,
        vfov: f64,
        aspect_ratio: f64,
        image_width: u32,
        image_height: u32,
    ) -> Self {
        let forward = direction.normalize();
        let right = forward.cross(&v_up).normalize();
        let up = right.cross(&forward);

        let theta = vfov.to_radians();
        let half_height = (theta / 2.0).tan();
        let viewport_height = 2.0 * half_height;
        let viewport_width = aspect_ratio * viewport_height;

        let focal_length = 1.0;
        let lower_left_corner = position + forward * focal_length
            - right * (viewport_width / 2.0)
            - up * (viewport_height / 2.0);
        let horizontal = right * viewport_width;
        let vertical = up * viewport_height;

        Self {
            position,
            direction: forward,
            viewport_width,
            viewport_height,
            image_width,
            image_height,
            lower_left_corner,
            horizontal,
            vertical,
        }
    }

    pub fn get_ray(&self, x: u32, y: u32) -> Ray {
        let u = (x as f64 + 0.5) / self.image_width as f64;
        let v = ((self.image_height - 1 - y) as f64 + 0.5) / self.image_height as f64;
        let point = self.lower_left_corner + self.horizontal * u + self.vertical * v;
        let direction = point - self.position;

        Ray::new(self.position, direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_camera() -> Camera {
        Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            1.0,
            101,
            101,
        )
    }

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn test_position_and_direction() {
        let camera = test_camera();

        assert_eq!(camera.position.x, 0.0);
        assert_eq!(camera.position.y, 0.0);
        assert_eq!(camera.position.z, 0.0);
        assert_eq!(camera.direction.x, 0.0);
        assert_eq!(camera.direction.y, 0.0);
        assert_eq!(camera.direction.z, -1.0);
    }

    #[test]
    fn test_viewport_calculation() {
        let camera = test_camera();

        assert!(approx_eq(camera.viewport_width, 2.0));
        assert!(approx_eq(camera.viewport_height, 2.0));
    }

    #[test]
    fn test_get_ray_center() {
        let camera = test_camera();
        let ray = camera.get_ray(50, 50);
        let direction = ray.direction.normalize();

        assert!(approx_eq(ray.origin.x, 0.0));
        assert!(approx_eq(ray.origin.y, 0.0));
        assert!(approx_eq(ray.origin.z, 0.0));
        assert!(approx_eq(direction.x, 0.0));
        assert!(approx_eq(direction.y, 0.0));
        assert!(approx_eq(direction.z, -1.0));
    }

    #[test]
    fn test_get_ray_corner() {
        let camera = test_camera();
        let ray = camera.get_ray(0, 0);
        let direction = ray.direction.normalize();

        assert!(direction.x < 0.0);
        assert!(direction.y > 0.0);
        assert!(direction.z < 0.0);
    }
}
