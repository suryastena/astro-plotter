use super::*;
#[derive(Debug, Clone)]
pub struct Simulation {
    pub start_t: Time,
    pub end_t: Time,
    pub global_timestep: Time, // individual physics configs and integrators can choose how to set their own timesteps but each time step is called, they must multiply up to make it equal to this
                               // TODO enforce this somehow - need to make sure that an integrator doesn't try to use a larger timestep than global
}

impl Default for Simulation {
    fn default() -> Self {
        Simulation {
            start_t: Time::new::<second>(0.0),
            end_t: Time::new::<second>(0.0),
            global_timestep: Time::new::<second>(1.0),
        }
    }
}

impl Simulation {
    pub fn new(start_t: Time, end_t: Time, global_timestep: Time) -> Self {
        Simulation {
            start_t,
            end_t,
            global_timestep,
        }
    }
}
