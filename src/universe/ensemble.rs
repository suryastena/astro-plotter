use super::{body::*, *};
use crate::universe::physics_config::PhysicsConfig;
use integration::integrator::{Integrator, IntegratorTrait};
use integration::physics_config::*;

// ensemble - this contains three main parts: SOA style arrays for object masses and component coordinates. Then it should contain a physics configuration. and finally an integrator
#[derive(Debug, PartialEq)]
pub struct Ensemble {
    pub size: usize, // the total number of bodies (i.e. how high the indices go)

    pub bodies: Vec<Body>, // this is so we can keep track of what is where and names and things

    pub integrator: integration::integrator::Integrator,

    pub physics_config: PhysicsConfig,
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
    
    pub ensemble_timestep_multiplier: f64, // note that this is a multiplier and so should be dimensionless!! wrong -> note that this is an absolute value in time, not a multiplier - as such it must always be <= the global timestep with which the simulation is made
   // pub timestep_function: fn(&Ensemble) -> Time, //this should be a way of allowing the ensemble to set its own timestep if needed - probably will just return a constant almost all the time 
    //TODO - make it inline always in integrators!!

    pub misc_numerical_params: Vec<(String, f64)>,

}


pub trait EnsembleTrait {
    fn step(&mut self, global_timestep: &Time);
}

impl EnsembleTrait for Ensemble {
    fn step(&mut self, global_timestep: &Time) {
        self.integrator.step(
            &self.physics_config,
            &mut self.x_coords,
            &mut self.y_coords,
            &mut self.z_coords,
            &mut self.x_velocities,
            &mut self.y_velocities,
            &mut self.z_velocities,
            &mut self.x_accelerations,
            &mut self.y_accelerations,
            &mut self.z_accelerations,
            &self.masses,
            &self.ensemble_timestep_multiplier,
            global_timestep,
            &self.misc_numerical_params); // TODO - the global timestep is a placeholder - each ensemble should carry around a function to calculate itself
    }


    // physics_config: &mut PhysicsConfig,

    // x_coords: &mut Vec<Length>,
    // y_coords: &mut Vec<Length>,
    // z_coords: &mut Vec<Length>,

    // x_velocities: &mut Vec<Velocity>,
    // y_velocities: &mut Vec<Velocity>,
    // z_velocities: &mut Vec<Velocity>,

    // x_accelerations: &mut Vec<Acceleration>,
    // y_accelerations: &mut Vec<Acceleration>,
    // z_accelerations: &mut Vec<Acceleration>,

    // masses: &Vec<Mass>,

    // ensemble_timestep_multiplier: &Time,
    // global_timestep: &Time



}

// impl Ensemble {
//     fn new(size: usize, bodies: Vec<Body>, integrator: Integrator, physics_config: PhysicsConfig, x) -> Self {

//     }
// }

// todo! - could add some of deref impl so that when you try to get an index you get something - i.e. some way to get a body back out again?
// add 'current coords' field to body and have the deref impl update them when called?



