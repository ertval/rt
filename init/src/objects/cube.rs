use crate::models::{Object, Hit, Ray, Vec3, Color, Cube, EPSILON};

impl Cube {
    pub fn new(center: Vec3, half_size: f64, color: Color) -> Self {
        Cube {
            center,
            half_size,
            color,
        }
    }
}

impl Object for Cube {
    fn intersect(&self, ray: &Ray) -> Option<Hit> {
        let min_x = self.center.x - self.half_size;
        let max_x = self.center.x + self.half_size;
        let min_y = self.center.y - self.half_size;
        let max_y = self.center.y + self.half_size;
        let min_z = self.center.z - self.half_size;
        let max_z = self.center.z + self.half_size;

        let mut t_near = f64::NEG_INFINITY;
        let mut t_far = f64::INFINITY;

        // X axis
        if ray.direction.x.abs() < EPSILON {
            if ray.origin.x < min_x || ray.origin.x > max_x {
                return None;
            }
        } else {
            let t1 = (min_x - ray.origin.x) / ray.direction.x;
            let t2 = (max_x - ray.origin.x) / ray.direction.x;
            t_near = t_near.max(t1.min(t2));
            t_far = t_far.min(t1.max(t2));
        }

        // Y axis
        if ray.direction.y.abs() < EPSILON {
            if ray.origin.y < min_y || ray.origin.y > max_y {
                return None;
            }
        } else {
            let t1 = (min_y - ray.origin.y) / ray.direction.y;
            let t2 = (max_y - ray.origin.y) / ray.direction.y;
            t_near = t_near.max(t1.min(t2));
            t_far = t_far.min(t1.max(t2));
        }

        // Z axis
        if ray.direction.z.abs() < EPSILON {
            if ray.origin.z < min_z || ray.origin.z > max_z {
                return None;
            }
        } else {
            let t1 = (min_z - ray.origin.z) / ray.direction.z;
            let t2 = (max_z - ray.origin.z) / ray.direction.z;
            t_near = t_near.max(t1.min(t2));
            t_far = t_far.min(t1.max(t2));
        }

        if t_near > t_far {
            return None;
        }

        let t = if t_near > EPSILON { t_near } else { t_far };
        if t < EPSILON {
            return None;
        }

        let point = ray.at(t);
        let local = point - self.center;
        let dx = (local.x.abs() - self.half_size).abs();
        let dy = (local.y.abs() - self.half_size).abs();
        let dz = (local.z.abs() - self.half_size).abs();

        let normal = if dx <= dy && dx <= dz {
            Vec3::new(local.x.signum(), 0.0, 0.0)
        } else if dy <= dz {
            Vec3::new(0.0, local.y.signum(), 0.0)
        } else {
            Vec3::new(0.0, 0.0, local.z.signum())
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
    fn test_cube_new() {
        let cube = Cube::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color::new(0, 100, 255),
        );
        assert_eq!(cube.center, Vec3::new(0.0, 0.0, -5.0));
        assert_eq!(cube.half_size, 1.0);
        assert_eq!(cube.color, Color::new(0, 100, 255));
    }

    #[test]
    fn test_cube_intersect_front_face() {
        let cube = Cube::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color::new(0, 100, 255),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        );
        let hit = cube.intersect(&ray).unwrap();
        assert_eq!(hit.distance, 4.0); // center is at -5, front face is at -4
        assert_eq!(hit.point, Vec3::new(0.0, 0.0, -4.0));
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_cube_intersect_miss() {
        let cube = Cube::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color::new(0, 100, 255),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        );
        assert!(cube.intersect(&ray).is_none());
    }

    #[test]
    fn test_cube_intersect_from_inside() {
        let cube = Cube::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color::new(0, 100, 255),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, -5.0),
            Vec3::new(0.0, 0.0, -1.0),
        );
        let hit = cube.intersect(&ray).unwrap();
        assert_eq!(hit.distance, 1.0); // center is -5, exit face is -6
        assert_eq!(hit.point, Vec3::new(0.0, 0.0, -6.0));
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, -1.0));
    }

    #[test]
    fn test_cube_intersect_behind() {
        let cube = Cube::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color::new(0, 100, 255),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        assert!(cube.intersect(&ray).is_none());
    }

    #[test]
    fn test_cube_intersect_corner_hit() {
        let cube = Cube::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            Color::new(0, 100, 255),
        );
        // Shoot at the top-right-front corner (1.0, 1.0, -4.0)
        let ray = Ray::new(
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        );
        let hit = cube.intersect(&ray).unwrap();
        assert_eq!(hit.distance, 4.0);
        assert_eq!(hit.point, Vec3::new(1.0, 1.0, -4.0));
        assert_eq!(hit.normal, Vec3::new(1.0, 0.0, 0.0));
    }
}
