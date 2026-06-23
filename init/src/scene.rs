use crate::models::{Ray, Object, Scene, Light, Hit};


impl Scene {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
        }
    }

    pub fn add_object(&mut self, object: Box<dyn Object>) {
        self.objects.push(object);
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn closest_hit(&self, ray: &Ray) -> Option<Hit> {
        let mut closest_hit: Option<Hit> = None;
        let mut closest_distance = f64::INFINITY;

        for object in &self.objects {
            if let Some(hit) = object.intersect(ray) {
                if hit.distance < closest_distance {
                    closest_distance = hit.distance;
                    closest_hit = Some(hit);
                }
            }
        }

        closest_hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Sphere, Vec3, Color};
    
    #[test]
    fn test_scene_new() {
        let scene = Scene::new();
        assert_eq!(scene.objects.len(), 0);
        assert_eq!(scene.lights.len(), 0);
    }

    #[test]
    fn test_scene_add_object() {
        let mut scene = Scene::new();
        let sphere = Sphere::new(Vec3::new(0.0, 0.0, 0.0), 1.0, Color::new(255, 0, 0));
        scene.add_object(Box::new(sphere));
        assert_eq!(scene.objects.len(), 1);
    }

    #[test]
    fn test_scene_add_light() {
        let mut scene = Scene::new();
        let light = Light::new(Vec3::new(0.0, 0.0, 0.0), 1.0);
        scene.add_light(light);
        assert_eq!(scene.lights.len(), 1);
    }
}
