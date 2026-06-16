use crate::models::{Camera, Scene, Renderer, Color, Ray, Vec3};
impl Renderer {
    pub fn new(camera:Camera, scene:Scene) -> Self{
        Self{
            camera,
            scene,  
        }
    }

    pub fn trace_ray(&self, ray: &Ray) -> Color {
        if let Some(hit) = self.scene.closest_hit(ray) {
            
            let light = &self.scene.lights[0];
            let light_dir = (light.position - hit.point).normalize();
            let brightness = (hit.normal.dot(&light_dir)* light.brightness).clamp(0.0 , 1.0);

            hit.color.brightness(brightness)
        }else{
            Color::new(0, 0, 0)
        }
    }

    pub fn render(&self) {
        println!("P3");
        println!("{} {}", self.camera.image_width, self.camera.image_height);
        println!("255");

        for y in 0..self.camera.image_height {
            for x in 0..self.camera.image_width {
                let ray = self.camera.get_ray(x as u32, y as u32);
                let color = self.trace_ray(&ray);

                println!("{} {} {}", color.r, color.g, color.b);
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_renderer_new() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            800.0 / 600.0,
            800,
            600,
        );
        let scene = Scene::new();
        let renderer = Renderer::new(camera, scene);
        assert_eq!(renderer.camera.image_width, 800);
        assert_eq!(renderer.camera.image_height, 600);
    }

    #[test]
    fn test_renderer_trace_ray() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            800.0 / 600.0,
            800,
            600,
        );
        let scene = Scene::new();
        let renderer = Renderer::new(camera, scene);
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let color = renderer.trace_ray(&ray);
        assert_eq!(color.r, 0);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
    }

    #[test]
    fn test_renderer_render() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            800.0 / 600.0,
            800,
            600,
        );
        let scene = Scene::new();
        let renderer = Renderer::new(camera, scene);
        renderer.render();
    }

}
