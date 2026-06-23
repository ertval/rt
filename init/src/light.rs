use crate::models::{Light, Vec3};

impl Light {
    pub fn new(position: Vec3, brightness: f64) -> Self {
        Self {
            position,
            brightness,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let light = Light::new(Vec3::new(0.0, 0.0, 0.0), 1.0);
        assert_eq!(light.position, Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(light.brightness, 1.0);
    }
}