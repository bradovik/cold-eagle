pub struct ScrollState {
    pub offset: u16,
    pub max_offset: u16,
}

impl ScrollState {
    pub fn down(&mut self) {
        self.offset = self.offset.saturating_add(1).min(self.max_offset);
    }
    pub fn up(&mut self) {
        self.offset = self.offset.saturating_sub(1);
    }
}
