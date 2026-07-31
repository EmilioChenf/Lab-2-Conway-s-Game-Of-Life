pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub buffer: Vec<u32>,
    background_color: u32,
    current_color: u32,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Framebuffer {
            width,
            height,
            buffer: vec![0; width * height],
            background_color: 0x000000,
            current_color: 0xFFFFFF,
        }
    }

    pub fn clear(&mut self) {
        for pixel in self.buffer.iter_mut() {
            *pixel = self.background_color;
        }
    }

    pub fn point(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            self.buffer[y * self.width + x] = self.current_color;
        }
    }

    /// Returns the stored color, or `None` when the coordinate is outside.
    pub fn get_color(&self, x: usize, y: usize) -> Option<u32> {
        (x < self.width && y < self.height).then(|| self.buffer[y * self.width + x])
    }

    pub fn set_background_color(&mut self, color: u32) {
        self.background_color = color;
    }

    pub fn set_current_color(&mut self, color: u32) {
        self.current_color = color;
    }
}

#[cfg(test)]
mod tests {
    use super::Framebuffer;

    #[test]
    fn point_and_get_color_are_bounds_safe() {
        let mut framebuffer = Framebuffer::new(2, 2);
        framebuffer.set_current_color(0x123456);
        framebuffer.point(1, 1);
        framebuffer.point(10, 10);
        assert_eq!(framebuffer.get_color(1, 1), Some(0x123456));
        assert_eq!(framebuffer.get_color(2, 0), None);
    }
}
