use bevy::prelude::*;

use crate::engine::timing::clock::game_speed::GameSpeed;
use crate::engine::timing::clock::game_time::GameTime;

#[derive(Resource)]
pub struct TickTimer {
    pub timer: Timer,
}

pub fn tick_driver(
    time: Res<Time>,
    speed: Res<GameSpeed>,
    mut tick_timer: ResMut<TickTimer>,
    mut game_time: ResMut<GameTime>,
) {
    let multiplier = speed.multiplier();

    if multiplier == 0.0 {
        return;
    }

    let scaled_delta = time.delta().mul_f32(multiplier);

    tick_timer.timer.tick(scaled_delta);

    for _ in 0..tick_timer.timer.times_finished_this_tick() {
        game_time.tick();
    }
}

