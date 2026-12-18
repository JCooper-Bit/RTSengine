use bevy::ecs::resource::Resource;

#[derive(Resource, Copy, Clone, Debug)]
pub struct ScheduleFrequency {
    pub simulation_tick: u64,
    pub daily: u64,
    pub weekly: u64,
}

impl Default for ScheduleFrequency {
    fn default() -> Self {
        Self {
            simulation_tick: 1,
            daily: 2,
            weekly: 14,
        }
    }
}