// so
// overarching container is the universe - this should have a builder system for a simulation and the universe should be 

//types:
// universe - overarching container, runs a simulation object. you build the universe and pass it a simulation object which it then runs using the ensembles inside
// simulation - this contains just things like the start and end times and timestep
// ensemble - this contains three main parts: SOA style arrays for object masses and component coordinates. Then it should contain a physics configuration. and finally an integrator
// physics configuration - this should contain a method for getting the distance between objects, all needed constants, and a force law
// integrator - this should take a timestep and &muts to all the required items and modify them all in place


use integration;
mod universe;
use universe::{*, simulation::*};
use uom::si::{time::second, length, velocity, f64::{*, Time}};
mod constants;
use constants::{G, GravitationalConstant};
mod macros;
use macros::*;

// todo! put the base numerical type of UOM behind a feature gate so can just toggle like that between f32, f64, & bigint etc




fn main() {
    let u1: Universe = Universe::default();
    let sim1 = Simulation::new(Time::new::<second>(0.0), Time::new::<second>(100.0), Time::new::<second>(0.01));
    let u2 = Universe::new(vec![], sim1);
    u2.run_simulation();
}
