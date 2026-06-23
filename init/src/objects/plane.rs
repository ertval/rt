use crate::models::{Object, Hit, Ray, Vec3, Color, Plane, EPSILON};

impl Plane {
    pub fn new(point_on_plane: Vec3, normal: Vec3, color: Color) -> Self {
        Plane {
            point_on_plane,
            normal: normal.normalize(),
            color,
        }
    }
}

impl Object for Plane {
    fn intersect(&self, ray: &Ray) -> Option<Hit> {
        let denom = ray.direction.dot(&self.normal);
        if denom.abs() < EPSILON {
            return None;
        }

        let t = (self.point_on_plane - ray.origin).dot(&self.normal) / denom;
        if t < EPSILON {
            return None;
        }

        let point = ray.at(t);
        let normal = if denom > 0.0 {
            self.normal * -1.0
        } else {
            self.normal
        };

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
    fn test_plane_new() {
        let plane = Plane::new(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
            Color::new(128, 128, 128),
        );
        assert_eq!(plane.point_on_plane, Vec3::new(0.0, -1.0, 0.0));
        // Normal should be normalized
        assert_eq!(plane.normal, Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(plane.color, Color::new(128, 128, 128));
    }

    #[test]
    fn test_plane_intersect_direct_hit() {
        let plane = Plane::new(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Color::new(128, 128, 128),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
        );
        let hit = plane.intersect(&ray).unwrap();
        assert_eq!(hit.distance, 1.0);
        assert_eq!(hit.point, Vec3::new(0.0, -1.0, 0.0));
        assert_eq!(hit.normal, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn test_plane_intersect_miss_parallel() {
        let plane = Plane::new(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Color::new(128, 128, 128),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        assert!(plane.intersect(&ray).is_none());
    }

    #[test]
    fn test_plane_intersect_behind_ray() {
        let plane = Plane::new(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Color::new(128, 128, 128),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        );
        assert!(plane.intersect(&ray).is_none());
    }

    #[test]
    fn test_plane_intersect_normal_flip() {
        let plane = Plane::new(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Color::new(128, 128, 128),
        );
        // Ray origin below the plane, shooting upwards (hits from behind)
        let ray = Ray::new(
            Vec3::new(0.0, -2.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        );
        let hit = plane.intersect(&ray).unwrap();
        assert_eq!(hit.distance, 1.0);
        assert_eq!(hit.point, Vec3::new(0.0, -1.0, 0.0));
        assert_eq!(hit.normal, Vec3::new(0.0, -1.0, 0.0)); // normal should be flipped
    }
}
