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
        // TODO: Implement sphere intersection
        None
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
