use crate::models::Color;

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b }
    }
    pub fn brightness(&self, brightness: f64) -> Color {
        Color {
            r: (self.r as f64 * brightness).round() as u8,
            g: (self.g as f64 * brightness).round() as u8,
            b: (self.b as f64 * brightness).round() as u8,
        }
    }

    
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let color = Color::new(255, 0, 0);
        assert_eq!(color.r, 255);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
    }

    #[test]
    fn test_brightness() {
        let color = Color::new(255, 0, 0);
        let brightness = color.brightness(0.5);
        assert_eq!(brightness.r, 128);
        assert_eq!(brightness.g, 0);
        assert_eq!(brightness.b, 0);
    }
}
