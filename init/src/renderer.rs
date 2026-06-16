use crate::models::{Camera, Scene, Renderer};
impl Renderer {
    pub fn new(camera:Camera, scene:Scene) -> Self{
        Self{
            camera,
            scene,  
        }
    }
}