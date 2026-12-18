use bevy::prelude::*;
use crate::engine::timing::clock::game_time::GameTime;
use crate::engine::timing::clock::game_speed::GameSpeed;
use crate::engine::timing::clock::systems::{TickTimer, tick_driver};

pub struct TimingPlugin;

impl Plugin for TimingPlugin {
    fn build(&self, app: &mut App) {
        app
        .insert_resource(GameTime::default())
        .insert_resource(GameSpeed::Normal)
        .insert_resource(TickTimer {
                timer: Timer::from_seconds(0.05, TimerMode::Repeating),
            })
        .add_systems(Update, tick_driver);

    }
}

