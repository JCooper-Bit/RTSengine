mod frequency;
mod schedules;
mod systems;


use schedules::{SimulationTick, Daily, Weekly};
use systems::SchedulerState;
use frequency::ScheduleFrequency;

use bevy::prelude::*;

pub struct SchedulerPlugin;

impl Plugin for SchedulerPlugin {
    fn build(&self, app: &mut App) {
        app
        .init_schedule(SimulationTick)
        .init_schedule(Daily)
        .init_schedule(Weekly)
        .init_resource::<ScheduleFrequency>()
        .init_resource::<PendingSimulationTicks>()
        .init_resource::<SchedulerState>();
        
    }
}

pub use systems::{PendingSimulationTicks, scheduler_driver};
