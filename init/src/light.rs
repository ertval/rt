use crate::models::{Color, Light, Object, Ray, Vec3, Sphere};

impl Light {
    pub fn new(position: Vec3, brightness: f64) -> Self {
        Self {
            position,
            brightness,
        }
    }

    pub fn ray_hit(&self, ray: &Ray, object: &dyn Object) -> Color {
        if let Some(hit) = object.intersect(ray) {
            let light_dir = (self.position - hit.point).normalize();

            let brightness =
                (hit.normal.dot(&light_dir) * self.brightness).clamp(0.0, 1.0);

            hit.color.brightness(brightness)
        } else {
            Color::new(0, 0, 0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let light = Light::new(Vec3::new(0.0, 0.0, 0.0), 1.0);
        assert_eq!(light.position, Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(light.brightness, 1.0);
    }
    
    #[test]
    fn test_ray_hit() {
        let light = Light::new(Vec3::new(0.0, 0.0, 0.0), 1.0);
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let object = Sphere::new(Vec3::new(0.0, 0.0, -5.0), 1.0, Color::new(255, 0, 0));
        let color = light.ray_hit(&ray, &object);
        assert_eq!(color, Color::new(255, 0, 0));
    }

}