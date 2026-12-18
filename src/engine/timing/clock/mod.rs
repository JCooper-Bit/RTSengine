mod game_time;
mod game_speed;
mod systems;



use bevy::prelude::*;
use game_time::GameTime;
use game_speed::GameSpeed;
use systems::TickTimer;

pub struct ClockPlugin;

impl Plugin for ClockPlugin {
    fn build(&self, app: &mut App) {
        app
        .insert_resource(GameTime::default())
        .insert_resource(GameSpeed::Normal)
        .insert_resource(TickTimer {
                timer: Timer::from_seconds(0.05, TimerMode::Repeating),
            });

    }
}


pub use systems::tick_driver;
