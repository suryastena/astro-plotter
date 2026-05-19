use crate::universe::physics_config::PhysicsConfig;
use integration::integrator::IntegratorTrait;
use super::{*, body::*};

// ensemble - this contains three main parts: SOA style arrays for object masses and component coordinates. Then it should contain a physics configuration. and finally an integrator
#[derive(Debug)]
pub struct Ensemble {
    size: usize,

    bodies: Vec<Body>, // this is so we can keep track of what is where and names and things

    integrator: integration::integrator::Integrator,

    physics_config: PhysicsConfig,
    // TODO - convert this all to use https://github.com/tim-harding/soa-rs ?
    
    pub x_coords: Vec<Length>,
    pub y_coords: Vec<Length>,
    pub z_coords: Vec<Length>,

    pub x_velocities: Vec<Velocity>,
    pub y_velocities: Vec<Velocity>,
    pub z_velocities: Vec<Velocity>,

    pub x_accelerations: Vec<Acceleration>,
    pub y_accelerations: Vec<Acceleration>,
    pub z_accelerations: Vec<Acceleration>,

    pub masses: Vec<Mass>,

}

pub trait EnsembleTrait {
    fn step(&self, global_timestep: &Time);
}

impl EnsembleTrait for Ensemble {
    fn step(&self, global_timestep: &Time) {
        self.integrator.step(global_timestep) // TODO - the global timestep is a placeholder - should probably be calculated later?
    }
}