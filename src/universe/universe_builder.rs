

use super::{Universe, body::*, physics_config::*, Simulation, Ensemble};

#[derive(Default, Debug)]
pub struct UniverseBuilder {
    bodies: Vec<Body>,
    physics_config: PhysicsConfig,
    ensembles: Vec<Ensemble>,
    simulation: Simulation,
}

impl UniverseBuilder {
    pub fn new() -> Self {
        UniverseBuilder::default()
    }

    pub fn add_simulation(mut self, simulation: Simulation) -> Self {
        self.simulation = simulation;
        self
    }

    

    pub fn add_bodies(mut self, bodies: Vec<Body>) -> Self {
        self.bodies = bodies;
        self
    }

    pub fn add_body(mut self, body: Body) -> Self {
        self.bodies.push(body);
        self
    }

    pub fn physics_config(mut self, physics_config: PhysicsConfig) -> Self {
        self.physics_config = physics_config;
        self
    }

    // Not intended for manual use - build() should create state automatically
    // pub fn set_state(mut self, state: UniverseState) -> Self {
    //     self.state = state;
    //     self
    // }

    pub fn build(mut self) -> Universe {
        // don't forget to set the correct indices for the bodies

        // TODO!
        todo!()

    }
}


















//     pub fn build(mut self) -> Universe {
        
//         //should add the appropriate index to each body in self.bodies

//         let mut x_coords: Vec<f64> = vec![];
//         let mut y_coords: Vec<f64> = vec![];
//         let mut z_coords: Vec<f64> = vec![];

//         let mut x_velocities: Vec<f64> = vec![];
//         let mut y_velocities: Vec<f64> = vec![];
//         let mut z_velocities: Vec<f64> = vec![];

//         let mut masses: Vec<f64> = vec![];

//         let _: Vec<_> = self
//             .bodies
//             .iter_mut()
//             .map(|body| {
//                 x_coords.push(body.initial_position_xyz[0]);
//                 y_coords.push(body.initial_position_xyz[1]);
//                 z_coords.push(body.initial_position_xyz[2]);

//                 x_velocities.push(body.initial_velocity_xyz[0]);
//                 y_velocities.push(body.initial_velocity_xyz[1]);
//                 z_velocities.push(body.initial_velocity_xyz[2]);

//                 masses.push(body.mass);

//                 // now set label in the body that tells us which index its data lives in
//                 body.index = x_coords.len() - 1;
//             })
//             .collect();

//         self.state = UniverseState {
//             x_coords,
//             y_coords,
//             z_coords,
//             x_velocities,
//             y_velocities,
//             z_velocities,
//             masses,
//         };

//         Universe {
//             global_time: self.global_time,
//             bodies: self.bodies,
//             physics_config: self.physics_config,
//             state: self.state
//         }
//     }
// }

// #[cfg(test)]
// mod tests {

//     use super::*;

//     #[test]
//     fn test_builder() {
//         // Sun-like body at origin
//         let sun = Body {
//             name: String::from("Sun"),
//             index: 0,
//             flags: vec![0, 1],
//             initial_position_xyz: [0.0, 0.0, 0.0],
//             initial_velocity_xyz: [0.0, 0.0, 0.0],
//             mass: 1.989e30, // kg
//         };

//         // Earth-like body
//         let earth = Body {
//             name: String::from("Earth"),
//             index: 1,
//             flags: vec![2, 3, 5],
//             initial_position_xyz: [1.496e11, 0.0, 0.0], // ~1 AU from sun
//             initial_velocity_xyz: [0.0, 29780.0, 0.0],  // ~orbital velocity in m/s
//             mass: 5.972e24,                             // kg
//         };

//         // Moon-like body
//         let moon = Body {
//             name: String::from("Moon"),
//             index: 2,
//             flags: vec![3],
//             initial_position_xyz: [1.496e11 + 3.844e8, 0.0, 0.0], // Earth distance + lunar distance
//             initial_velocity_xyz: [0.0, 29780.0 + 1022.0, 0.0], // Earth velocity + lunar orbital velocity
//             mass: 7.342e22,                                     // kg
//         };

//         // Small test body
//         let probe = Body {
//             name: String::from("Test Probe"),
//             index: 3,
//             flags: vec![],
//             initial_position_xyz: [1.0e9, 5.0e8, -2.0e8],
//             initial_velocity_xyz: [1500.0, -800.0, 300.0],
//             mass: 1000.0, // kg
//         };

//         // Vec of all bodies
//         let bodies = vec![sun, earth, moon, probe];

//         let universe = UniverseBuilder::new().add_bodies(bodies).build();
//         //dbg!(universe);

//         let correct_state = UniverseState {
//             x_coords: vec![0.0, 149600000000.0, 149984400000.0, 1000000000.0],
//             y_coords: vec![0.0, 0.0, 0.0, 500000000.0],
//             z_coords: vec![0.0, 0.0, 0.0, -200000000.0],
//             x_velocities: vec![0.0, 0.0, 0.0, 1500.0],
//             y_velocities: vec![0.0, 29780.0, 30802.0, -800.0],
//             z_velocities: vec![0.0, 0.0, 0.0, 300.0],
//             masses: vec![1.989e30, 5.972e24, 7.342e22, 1000.0],
//         };

//         assert_eq!(universe.state, correct_state);
//     }
// }
