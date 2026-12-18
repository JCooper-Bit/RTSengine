use bevy::prelude::*;


use super::frequency::ScheduleFrequency;
use super::schedules::{SimulationTick, Daily, Weekly};

#[derive(Resource, Default)]
pub struct PendingSimulationTicks(pub u64);


#[derive(Resource, Default)]
pub struct SchedulerState {
    pub total_ticks: u64,
}

pub fn scheduler_driver(world: &mut World) {
    let pending = {
        let mut pending = world.resource_mut::<PendingSimulationTicks>();
        let count = pending.0;
        pending.0 = 0;
        count
    };

    if pending == 0 {
        return;
    }

    let frequency = *world.resource::<ScheduleFrequency>();

    for _ in 0..pending {
        let total_ticks = {
            let mut state = world.resource_mut::<SchedulerState>();
            state.total_ticks += 1;
            state.total_ticks
        };

        // Runs every simulation tick.
        world.run_schedule(SimulationTick);

        // Runs at the configured daily interval.
        if total_ticks % frequency.daily == 0 {
            world.run_schedule(Daily);
        }

        // Runs at the configured weekly interval.
        if total_ticks % frequency.weekly == 0 {
            world.run_schedule(Weekly);
        }
    }
}