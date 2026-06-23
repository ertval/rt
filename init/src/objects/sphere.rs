use crate::models::{Object, Hit, Ray, Vec3, Color, Sphere, EPSILON};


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

        if t < EPSILON {
            t = (-b + sqrt_discriminant) / (2.0 * a);
        }

        if t < EPSILON {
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
    #[test]
        fn test_sphere_intersect_hit() {
            let sphere = Sphere::new(
                Vec3::new(0.0, 0.0, -5.0),
                1.0,
                Color { r: 255, g: 0, b: 0 },
            );

            let ray = Ray::new(
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -1.0),
            );

            let hit = sphere.intersect(&ray).unwrap();

            assert_eq!(hit.distance, 4.0);
            assert_eq!(hit.point, Vec3::new(0.0, 0.0, -4.0));
            assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
        }
    #[test]
        fn test_sphere_intersect_miss() {
            let sphere = Sphere::new(
                Vec3::new(0.0, 0.0, -5.0),
                1.0,
                Color { r: 255, g: 0, b: 0 },
            );

            let ray = Ray::new(
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            );

            assert!(sphere.intersect(&ray).is_none());
        }

    #[test]
    fn test_sphere_intersect_inside_acne() {
        let sphere = Sphere::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color { r: 255, g: 0, b: 0 },
        );
        // Ray starts exactly on the front surface of the sphere, pointing inward
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, -4.0),
            Vec3::new(0.0, 0.0, -1.0),
        );
        let hit = sphere.intersect(&ray).unwrap();
        // Should ignore the surface hit (distance 0) and hit the back wall (distance 2)
        assert_eq!(hit.distance, 2.0);
        assert_eq!(hit.point, Vec3::new(0.0, 0.0, -6.0));
    }

    #[test]
    fn test_sphere_intersect_surface_outward_acne() {
        let sphere = Sphere::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color { r: 255, g: 0, b: 0 },
        );
        // Ray starts exactly on the front surface of the sphere, pointing outward
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, -4.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        assert!(sphere.intersect(&ray).is_none());
    }
}
