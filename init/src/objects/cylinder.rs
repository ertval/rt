use crate::models::{Object, Hit, Ray, Vec3, Color, Cylinder, EPSILON};

impl Cylinder {
    pub fn new(center: Vec3, radius: f64, height: f64, color: Color) -> Self {
        Cylinder {
            center,
            radius,
            height,
            color,
        }
    }
}

impl Object for Cylinder {
    fn intersect(&self, ray: &Ray) -> Option<Hit> {
        let mut closest_t = f64::INFINITY;
        let mut closest_normal = Vec3::zero();

        let y_min = self.center.y - self.height / 2.0;
        let y_max = self.center.y + self.height / 2.0;

        // 1. Body intersection: (ox + t*dx - cx)^2 + (oz + t*dz - cz)^2 = r^2
        let dx = ray.origin.x - self.center.x;
        let dz = ray.origin.z - self.center.z;

        let a = ray.direction.x * ray.direction.x + ray.direction.z * ray.direction.z;
        let b = 2.0 * (dx * ray.direction.x + dz * ray.direction.z);
        let c = dx * dx + dz * dz - self.radius * self.radius;

        if a.abs() >= EPSILON {
            let discriminant = b * b - 4.0 * a * c;
            if discriminant >= 0.0 {
                let sqrt_disc = discriminant.sqrt();
                let t1 = (-b - sqrt_disc) / (2.0 * a);
                let t2 = (-b + sqrt_disc) / (2.0 * a);

                for t in [t1, t2] {
                    if t > EPSILON && t < closest_t {
                        let y_hit = ray.origin.y + t * ray.direction.y;
                        if y_hit >= y_min && y_hit <= y_max {
                            closest_t = t;
                            let hit_point = ray.at(t);
                            let local = hit_point - self.center;
                            let normal_proj = Vec3::new(local.x, 0.0, local.z);
                            closest_normal = if normal_proj.length() < EPSILON {
                                Vec3::new(1.0, 0.0, 0.0)
                            } else {
                                normal_proj.normalize()
                            };
                        }
                    }
                }
            }
        }

        // 2. Top cap: y = y_max
        if ray.direction.y.abs() >= EPSILON {
            let t_top = (y_max - ray.origin.y) / ray.direction.y;
            if t_top > EPSILON && t_top < closest_t {
                let hit_point = ray.at(t_top);
                let dist_sq = (hit_point.x - self.center.x) * (hit_point.x - self.center.x)
                    + (hit_point.z - self.center.z) * (hit_point.z - self.center.z);
                if dist_sq <= self.radius * self.radius {
                    closest_t = t_top;
                    closest_normal = Vec3::new(0.0, 1.0, 0.0);
                }
            }
        }

        // 3. Bottom cap: y = y_min
        if ray.direction.y.abs() >= EPSILON {
            let t_bottom = (y_min - ray.origin.y) / ray.direction.y;
            if t_bottom > EPSILON && t_bottom < closest_t {
                let hit_point = ray.at(t_bottom);
                let dist_sq = (hit_point.x - self.center.x) * (hit_point.x - self.center.x)
                    + (hit_point.z - self.center.z) * (hit_point.z - self.center.z);
                if dist_sq <= self.radius * self.radius {
                    closest_t = t_bottom;
                    closest_normal = Vec3::new(0.0, -1.0, 0.0);
                }
            }
        }

        if closest_t < f64::INFINITY {
            Some(Hit {
                distance: closest_t,
                point: ray.at(closest_t),
                normal: closest_normal,
                color: self.color,
            })
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cylinder_new() {
        let cyl = Cylinder::new(
            Vec3::new(0.0, 0.0, -5.0),
            0.5,
            2.0,
            Color::new(0, 200, 0),
        );
        assert_eq!(cyl.center, Vec3::new(0.0, 0.0, -5.0));
        assert_eq!(cyl.radius, 0.5);
        assert_eq!(cyl.height, 2.0);
        assert_eq!(cyl.color, Color::new(0, 200, 0));
    }

    #[test]
    fn test_cylinder_intersect_body() {
        let cyl = Cylinder::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            2.0,
            Color::new(0, 200, 0),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        );
        let hit = cyl.intersect(&ray).unwrap();
        assert_eq!(hit.distance, 4.0); // center is at -5, front body hit at -4
        assert_eq!(hit.point, Vec3::new(0.0, 0.0, -4.0));
        assert_eq!(hit.normal, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_cylinder_intersect_top_cap() {
        let cyl = Cylinder::new(
            Vec3::new(0.0, -2.0, -5.0), // top cap is at y = -1.0
            1.0,
            2.0,
            Color::new(0, 200, 0),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, -5.0),
            Vec3::new(0.0, -1.0, 0.0), // shoot downwards
        );
        let hit = cyl.intersect(&ray).unwrap();
        assert_eq!(hit.distance, 1.0);
        assert_eq!(hit.point, Vec3::new(0.0, -1.0, -5.0));
        assert_eq!(hit.normal, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn test_cylinder_intersect_bottom_cap() {
        let cyl = Cylinder::new(
            Vec3::new(0.0, 2.0, -5.0), // bottom cap is at y = 1.0
            1.0,
            2.0,
            Color::new(0, 200, 0),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, -5.0),
            Vec3::new(0.0, 1.0, 0.0), // shoot upwards
        );
        let hit = cyl.intersect(&ray).unwrap();
        assert_eq!(hit.distance, 1.0);
        assert_eq!(hit.point, Vec3::new(0.0, 1.0, -5.0));
        assert_eq!(hit.normal, Vec3::new(0.0, -1.0, 0.0));
    }

    #[test]
    fn test_cylinder_intersect_miss() {
        let cyl = Cylinder::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            2.0,
            Color::new(0, 200, 0),
        );
        let ray = Ray::new(
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        );
        assert!(cyl.intersect(&ray).is_none());
    }

    #[test]
    fn test_cylinder_intersect_behind() {
        let cyl = Cylinder::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            2.0,
            Color::new(0, 200, 0),
        );
        let ray = Ray::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0), // shoot opposite direction
        );
        assert!(cyl.intersect(&ray).is_none());
    }

    #[test]
    fn test_cylinder_intersect_y_range_miss() {
        let cyl = Cylinder::new(
            Vec3::new(0.0, 0.0, -5.0),
            1.0,
            2.0, // y-range from -1.0 to 1.0
            Color::new(0, 200, 0),
        );
        // Ray at y = 2.0 (outside range) shooting straight through the cylinder body region
        let ray = Ray::new(
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        );
        assert!(cyl.intersect(&ray).is_none());
    }
}
