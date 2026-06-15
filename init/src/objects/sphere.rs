use crate::models::{Object, Hit, Ray, Vec3, Color, Sphere};


impl Sphere {
    pub fn new(center: Vec3, radius: f64, color: Color) -> Self {
        Sphere {
            center,
            radius,
            color,
        }
    }
}

impl Object for Sphere {
    fn intersect(&self, ray: &Ray) -> Option<Hit> {
        let oc = ray.origin - self.center;

        let a = ray.direction.dot(&ray.direction);
        let b = 2.0 * oc.dot(&ray.direction);
        let c = oc.dot(&oc) - self.radius * self.radius;

        let discriminant = b * b - 4.0 * a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrt_discriminant = discriminant.sqrt();

        let mut t = (-b - sqrt_discriminant) / (2.0 * a);

        if t < 0.0 {
            t = (-b + sqrt_discriminant) / (2.0 * a);
        }

        if t < 0.0 {
            return None;
        }

        let point = ray.at(t);
        let normal = (point - self.center).normalize();

        Some(Hit {
            distance: t,
            point,
            normal,
            color: self.color,
        })
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
        fn test_sphere_new() {
            let sphere = Sphere::new(
                Vec3::new(0.0, 0.0, -5.0),
                1.0,
                Color { r: 255, g: 0, b: 0 },
            );

            assert_eq!(sphere.center, Vec3::new(0.0, 0.0, -5.0));
            assert_eq!(sphere.radius, 1.0);
            assert_eq!(sphere.color, Color { r: 255, g: 0, b: 0 });
        }
}
