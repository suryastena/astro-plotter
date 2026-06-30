use super::{integrators::euler_integrator::*, physics_config::*, *};

#[derive(Debug, PartialEq)]
pub enum Integrator {
    Euler(EulerIntegrator),
}

// so the issue is that the ensemble contains an integrator but the integrator needs to be able to update the ensemble, and can't just pass a mutable refderence to the whole parent in as different crate, unknown type
pub trait IntegratorTrait {
    fn step(
        &mut self,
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
        ensemble_timestep_multiplier: &f64,
        global_timestep: &Time,
        misc_numerical_params: &Vec<(String, f64)> // this is any misc data that needs passing in (e.g. could be a range cutoff or something (unitless)). Takes the form of &vec[("name of misc numerical parameter", valuef64)]
    );
}

impl Default for Integrator {
    fn default() -> Self {
        Integrator::Euler(EulerIntegrator::default())
    }
}

// todo! need to enforce somehow that the integrator makes sure to divide the global timestep by the ensemble timestep and correctly executes that many steps
impl IntegratorTrait for Integrator {
    fn step(
        &mut self,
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

        ensemble_timestep_multiplier: &f64,
        global_timestep: &Time,

        misc_numerical_params: &Vec<(String, f64)>,
    ) {
        match self {
            Integrator::Euler(integrator) => integrator.step(
                physics_config,
                x_coords,
                y_coords,
                z_coords,
                x_velocities,
                y_velocities,
                z_velocities,
                x_accelerations,
                y_accelerations,
                z_accelerations,
                masses,
                ensemble_timestep_multiplier,
                global_timestep,
                misc_numerical_params,
            ),
        }
    }
}
