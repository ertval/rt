pub const EPSILON: f64 = 1e-4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub position: Vec3,
    pub direction: Vec3,
    pub viewport_width: f64,
    pub viewport_height: f64,
    pub image_width: u32,
    pub image_height: u32,
    pub lower_left_corner: Vec3,
    pub horizontal: Vec3,
    pub vertical: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub distance: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub color: Color,
}

pub trait Object {
    fn intersect(&self, ray: &Ray) -> Option<Hit>;
}

pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub color: Color,
}

pub struct Light{
    pub position: Vec3,
    pub brightness: f64,
}

pub struct Scene {
    pub objects: Vec<Box<dyn Object>>,
    pub lights: Vec<Light>,
}

pub struct Renderer {
    pub scene: Scene,
    pub camera: Camera,
}

pub struct Plane {
    pub point_on_plane: Vec3,
    pub normal: Vec3,
    pub color: Color,
}

pub struct Cube {
    pub center: Vec3,
    pub half_size: f64,
    pub color: Color,
}

pub struct Cylinder {
    pub center: Vec3,
    pub radius: f64,
    pub height: f64,
    pub color: Color,
}
