use bevy::prelude::*;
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

#[derive(Resource)]
pub enum GameSpeed {
    Paused,
    Normal,
    Fast,
    VeryFast,
}

impl GameSpeed {
    pub fn multiplier(&self) -> f32 {
        match self {
            GameSpeed::Paused => 0.0,
            GameSpeed::Normal => 1.0,
            GameSpeed::Fast => 2.0,
            GameSpeed::VeryFast => 5.0,
        }
    }
}

#[derive(Resource)]
struct TickTimer {
    timer: Timer,
}

fn tick_driver(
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

