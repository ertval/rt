use crate::models::{Ray, Vec3};

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self { origin, direction }
    }

    pub fn at(&self, t: f64) -> Vec3 {
        self.origin + self.direction * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let origin = Vec3::new(0.0, 0.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let ray = Ray::new(origin, direction);

        assert_eq!(ray.origin.x, 0.0);
        assert_eq!(ray.origin.y, 0.0);
        assert_eq!(ray.origin.z, 0.0);
        assert_eq!(ray.direction.x, 1.0);
        assert_eq!(ray.direction.y, 0.0);
        assert_eq!(ray.direction.z, 0.0);
    }

    #[test]
    fn test_at() {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 1.0, 0.0));
        let point = ray.at(2.0);

        assert_eq!(point.x, 1.0);
        assert_eq!(point.y, 4.0);
        assert_eq!(point.z, 3.0);
    }
}
