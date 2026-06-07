// so
// overarching container is the universe - this should have a builder system for a simulation and the universe should be

//types:
// universe - overarching container, runs a simulation object. you build the universe and pass it a simulation object which it then runs using the ensembles inside
// simulation - this contains just things like the start and end times and timestep
// ensemble - this contains three main parts: SOA style arrays for object masses and component coordinates. Then it should contain a physics configuration. and finally an integrator
// physics configuration - this should contain a method for getting the distance between objects, all needed constants, and a force law
// integrator - this should take a timestep and &muts to all the required items and modify them all in place

use integration::{integrator::Integrator, *, physics_config::*, constants};
mod universe;
use universe::{body::Body, ensemble_builder::*, simulation::*, *};
use uom::si::{
    f64::{Time, *},
    length,
    time::{hour, second},
    velocity,
};
use constants::{G, GravitationalConstant};
mod macros;

// todo! put the base numerical type of UOM behind a feature gate so can just toggle like that between f32, f64, & bigint etc

fn main() {
    let u1: Universe = Universe::default();
    let sim1 = Simulation::new(
        Time::new::<second>(0.0),
        Time::new::<hour>(100000000.0),
        Time::new::<hour>(100.0),
    );
    let u2 = Universe::new(vec![], sim1.clone());

    let sun = Body {
        name: String::from("Sun"),
        id: 0,
        flags: vec![0, 1],
        initial_position_xyz: lengths!(0.0, 0.0, 0.0).try_into().unwrap(), //[Length::new(0.0), Length::new(0.0), Length::new(0.0)],
        initial_velocity_xyz: velocities!(0.0, 0.0, 0.0).try_into().unwrap(), //[Velocity::new(0.0), Velocity::new(0.0), Velocity::new(0.0)],
        mass: mass!(1.989e30),
    };

    let earth = Body {
        name: String::from("Earth"),
        id: 1,
        flags: vec![2, 3, 5],
        initial_position_xyz: lengths!(1.496e11, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 29780.0, 0.0).try_into().unwrap(),
        mass: mass!(5.972e24),
    };

    let ensemble1 = EnsembleBuilder::new()
        .add_bodies(vec![sun, earth])
        .add_integrator(Integrator::default())
        .add_physics_config(PhysicsConfig::default())
        .build()
        .unwrap();

    let mut u3 = Universe::new(vec![ensemble1], sim1.clone());

    u3.run_simulation();
}
