use bevy::ecs::resource::Resource;


#[derive(Resource)]
pub struct GameTime {
    pub total_ticks: u32
}

impl Default for GameTime {
    fn default() -> Self {
        Self { total_ticks: 0}
    }
}

impl GameTime {
    pub fn tick(&mut self) {
        self.total_ticks += 1;
        println!("tick");
    }
}