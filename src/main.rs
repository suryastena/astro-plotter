// so
// overarching container is the universe - this should have a builder system for a simulation and the universe should be

//types:
// universe - overarching container, runs a simulation object. you build the universe and pass it a simulation object which it then runs using the ensembles inside
// simulation - this contains just things like the start and end times and timestep
// ensemble - this contains three main parts: SOA style arrays for object masses and component coordinates. Then it should contain a physics configuration. and finally an integrator
// physics configuration - this should contain a method for getting the distance between objects, all needed constants, and a force law
// integrator - this should take a timestep and &muts to all the required items and modify them all in place

use std::{cell::RefCell, default};

use integration::{constants, integrator::Integrator, physics_config::*, *};
mod universe;
use constants::{G, GravitationalConstant};
use universe::{body::Body, ensemble_builder::*, simulation::*, *};
use uom::si::{
    f64::{Time, *},
    length,
    time::{hour, second},
    velocity,
};
mod macros;

// todo! put the base numerical type of UOM behind a feature gate so can just toggle like that between f32, f64, & bigint etc

fn main() {
    let u1: Universe = Universe::default();
    let sim1 = Simulation::new(
        Time::new::<second>(0.0),
        Time::new::<hour>(800.0),
        Time::new::<hour>(0.1),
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

    let moon = Body {
        name: String::from("Moon"),
        id: 2,
        flags: vec![3],
        initial_position_xyz: lengths!(1.496e11 + 3.844e8, 0.0, 0.0).try_into().unwrap(), // Earth distance + lunar distance
        initial_velocity_xyz: velocities!(0.0, 29780.0 + 1022.0, 0.0).try_into().unwrap(), // Earth velocity + lunar orbital velocity
        mass: mass!(7.342e22),
    };

    const FIGURE8_MASS: f64 = 1.0e24;

    let figure8_a = Body {
        name: String::from("Figure8 A"),
        id: 10,
        flags: vec![],
        initial_position_xyz: lengths!(9.7000436e8, -2.4308753e8, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(120.43, 111.68, 0.0).try_into().unwrap(),
        //initial_velocity_xyz: velocities!(120.43, 111.68, 100.0).try_into().unwrap(),
        mass: mass!(FIGURE8_MASS),
    };

    let figure8_b = Body {
        name: String::from("Figure8 B"),
        id: 11,
        flags: vec![],
        initial_position_xyz: lengths!(-9.7000436e8, 2.4308753e8, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(120.43, 111.68, 0.0).try_into().unwrap(),
        mass: mass!(FIGURE8_MASS),
    };

    let figure8_c = Body {
        name: String::from("Figure8 C"),
        id: 12,
        flags: vec![],
        initial_position_xyz: lengths!(0.0, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(-240.86, -223.36, 0.0).try_into().unwrap(),
        mass: mass!(FIGURE8_MASS),
    };

    let jupiter = Body {
        name: String::from("Jupiter"),
        id: 0,
        flags: vec![0],
        initial_position_xyz: lengths!(0.0, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 0.0, 0.0).try_into().unwrap(),
        mass: mass!(1.89813e27),
    };

    let io = Body {
        name: String::from("Io"),
        id: 1,
        flags: vec![1],
        initial_position_xyz: lengths!(4.217e8, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 17334.0, 0.0).try_into().unwrap(),
        mass: mass!(8.9319e22),
    };

    let europa = Body {
        name: String::from("Europa"),
        id: 2,
        flags: vec![1],
        initial_position_xyz: lengths!(6.711e8, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 13740.0, 0.0).try_into().unwrap(),
        mass: mass!(4.7998e22),
    };

    let ganymede = Body {
        name: String::from("Ganymede"),
        id: 3,
        flags: vec![1],
        initial_position_xyz: lengths!(1.0704e9, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 10880.0, 0.0).try_into().unwrap(),
        mass: mass!(1.4819e23),
    };

    let callisto = Body {
        name: String::from("Callisto"),
        id: 4,
        flags: vec![1],
        initial_position_xyz: lengths!(1.8827e9, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 8204.0, 0.0).try_into().unwrap(),
        mass: mass!(1.0759e23),
    };

    let amalthea = Body {
        name: String::from("Amalthea"),
        id: 5,
        flags: vec![1],
        initial_position_xyz: lengths!(1.814e8, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 26400.0, 0.0).try_into().unwrap(),
        mass: mass!(2.08e18),
    };

    let himalia = Body {
        name: String::from("Himalia"),
        id: 6,
        flags: vec![1],
        initial_position_xyz: lengths!(1.1461e10, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 3320.0, 0.0).try_into().unwrap(),
        mass: mass!(4.19e18),
    };

    let elara = Body {
        name: String::from("Elara"),
        id: 7,
        flags: vec![1],
        initial_position_xyz: lengths!(1.1741e10, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 3280.0, 0.0).try_into().unwrap(),
        mass: mass!(8.7e17),
    };

    let pasiphae = Body {
        name: String::from("Pasiphae"),
        id: 8,
        flags: vec![1],
        initial_position_xyz: lengths!(2.364e10, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 2310.0, 0.0).try_into().unwrap(),
        mass: mass!(3.0e17),
    };

    let sinope = Body {
        name: String::from("Sinope"),
        id: 9,
        flags: vec![1],
        initial_position_xyz: lengths!(2.391e10, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 2300.0, 0.0).try_into().unwrap(),
        mass: mass!(7.5e16),
    };

    let lysithea = Body {
        name: String::from("Lysithea"),
        id: 10,
        flags: vec![1],
        initial_position_xyz: lengths!(1.1717e10, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 3290.0, 0.0).try_into().unwrap(),
        mass: mass!(6.3e16),
    };

    let carme = Body {
        name: String::from("Carme"),
        id: 11,
        flags: vec![1],
        initial_position_xyz: lengths!(2.346e10, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 2320.0, 0.0).try_into().unwrap(),
        mass: mass!(1.3e17),
    };

    let ananke = Body {
        name: String::from("Ananke"),
        id: 12,
        flags: vec![1],
        initial_position_xyz: lengths!(2.128e10, 0.0, 0.0).try_into().unwrap(),
        initial_velocity_xyz: velocities!(0.0, 2440.0, 0.0).try_into().unwrap(),
        mass: mass!(3.8e16),
    };

    let bodies_1 = vec![sun, earth, moon];
    let three_bodies = vec![figure8_a, figure8_b, figure8_c];
    let jovian_system = vec![
        jupiter, io, europa, ganymede, callisto, amalthea, himalia, elara, pasiphae, sinope,
        lysithea, carme, ananke,
    ];

    

    let ensemble1 = EnsembleBuilder::new()
        .add_bodies(jovian_system)
        .add_integrator(Integrator::default())
        .add_physics_config(PhysicsConfig::default())
        .build()
        .unwrap();

    let mut u3 = Universe::new(vec![ensemble1], sim1.clone());

    u3.run_simulation();
}
