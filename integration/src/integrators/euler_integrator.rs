use crate::integrator::{Integrator, IntegratorTrait};
use super::{*, physics_config::PhysicsConfig};

#[derive(Debug, PartialEq)]
pub struct EulerIntegrator{}

impl IntegratorTrait for EulerIntegrator {
    fn step(&mut self,
        physics_config: &PhysicsConfig,
        x_coords: &mut Vec<Length>,
        y_coords: &mut Vec<Length>,
        z_coords: &mut Vec<Length>,
        x_velocities: &mut Vec<Velocity>,
        y_velocities: &mut Vec<Velocity>,
        z_velocities: &mut Vec<Velocity>,
        x_accelerations: &mut Vec<Acceleration>,
        y_accelerations: &mut Vec<Acceleration>,
        z_accelerations: &mut Vec<Acceleration>,
        masses: &Vec<Mass>,
        ensemble_timestep_multiplier: &Time,
        global_timestep: &Time,
    ) {
        
    }
}

impl Default for EulerIntegrator {
    fn default() -> Self {
        EulerIntegrator {  }
    }
}