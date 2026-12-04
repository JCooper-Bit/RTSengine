pub struct GameTime {
    pub total_days: u32
}

impl Default for GameTime {
    fn default() -> Self {
        Self { total_days: 0}
    }
}

impl GameTime {
    pub fn tick(&mut self) {
        self.total_days += 1
    }
}