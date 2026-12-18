use bevy::prelude::*;

use super::clock::{ClockPlugin, tick_driver};
use super::scheduler::{SchedulerPlugin, scheduler_driver};

pub struct TimingPlugin;

impl Plugin for TimingPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_plugins(ClockPlugin)
        .add_plugins(SchedulerPlugin)
        .add_systems(Update, (tick_driver, scheduler_driver).chain())
        ;
    }
}




