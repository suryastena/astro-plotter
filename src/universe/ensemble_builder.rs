use uom::ConstZero;

use super::{Ensemble, body::*, integrator::Integrator, physics_config::*, *};

// each ensemble builder instance creates only 1 ensemble
#[derive(Debug)]
pub struct EnsembleBuilder {
    physics_config: PhysicsConfig,
    bodies: Vec<Body>,
    integrator: Integrator,
    ensemble_timestep_multiplier: f64,
    //timestep_function: fn(&Ensemble, Time) -> Time,
    misc_numerical_params: Vec<(String, f64)>,
}

impl Default for EnsembleBuilder {
    fn default() -> Self {
    //     fn identity_timestep(ens: &Ensemble, global_timestep: Time) -> Time {
    //         global_timestep
    //     }

        EnsembleBuilder { physics_config: PhysicsConfig::default(), bodies: vec![], integrator: Integrator::default(), ensemble_timestep_multiplier: 1.0f64, misc_numerical_params: vec![("".to_string(), 0.0f64)]}//timestep_function: identity_timestep(&self, global_timestep) }
    }
}




impl EnsembleBuilder {
    pub fn new() -> Self {
        EnsembleBuilder::default()
    }

    pub fn add_integrator(mut self, integ: Integrator) -> Self {
        self.integrator = integ;
        self
    }

    pub fn add_bodies(mut self, bodies: Vec<Body>) -> Self {
        self.bodies.extend(bodies);
        self
    }

    pub fn add_body(mut self, body: Body) -> Self {
        self.bodies.push(body);
        self
    }

    pub fn add_physics_config(mut self, physics_config: PhysicsConfig) -> Self {
        self.physics_config = physics_config;
        self
    }

    pub fn add_ensemble_timestep_multiplier(mut self, ensemble_timestep_multiplier: f64) -> Self {
        self.ensemble_timestep_multiplier = ensemble_timestep_multiplier;
        self
    }

    pub fn add_misc_numerical_params(mut self, params: Vec<(String, f64)>) -> Self {
        self.misc_numerical_params = params;
        self
    }

    // pub fn add_timestep_function(mut self, timestep_function: fn(&Ensemble) -> Time) -> Self {
    //     self.timestep_function = timestep_function;
    //     self
    // }

    fn check_for_duplicate_body_ids(&self) -> Result<(), String> {
        let mut uniques = self
            .bodies
            .iter()
            .map(|body| body.id)
            .collect::<Vec<usize>>();

        uniques.sort();
        uniques.dedup();

        match uniques.len() as isize - self.bodies.len() as isize {
            0 => Ok(()),
            _ => Err("Failed to build ensemble - duplicate IDs found".to_string()),
        }
    }

    pub fn build(self) -> Result<Ensemble, String> {
        // todo! add something to check no duplicate ids!!
        let size = self.bodies.len();

        let mut x_coords = vec![];
        let mut y_coords = vec![];
        let mut z_coords = vec![];

        let mut x_velocities = vec![];
        let mut y_velocities = vec![];
        let mut z_velocities = vec![];

        // start everything with zero accelerations for simplicity
        let mut x_accelerations = vec![];
        let mut y_accelerations = vec![];
        let mut z_accelerations = vec![];

        let mut masses = vec![];
        
        self.bodies.iter().for_each(|body| {
            x_coords.push(body.initial_position_xyz[0]);
            y_coords.push(body.initial_position_xyz[1]);
            z_coords.push(body.initial_position_xyz[2]);

            x_velocities.push(body.initial_velocity_xyz[0]);
            y_velocities.push(body.initial_velocity_xyz[1]);
            z_velocities.push(body.initial_velocity_xyz[2]);

            // start everything with zero accelerations for simplicity
            x_accelerations.push(Acceleration::ZERO);
            y_accelerations.push(Acceleration::ZERO);
            z_accelerations.push(Acceleration::ZERO);

            masses.push(body.mass)
        });

        match self.check_for_duplicate_body_ids() {
            Err(e) => Err(e),
            Ok(()) => Ok(Ensemble {
                size,
                bodies: self.bodies,
                integrator: self.integrator,
                physics_config: self.physics_config,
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
                ensemble_timestep_multiplier: self.ensemble_timestep_multiplier,
                misc_numerical_params: self.misc_numerical_params,
            }),
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_ensemble_builder() {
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

        let probe = Body {
            name: String::from("Test Probe"),
            id: 3,
            flags: vec![],
            initial_position_xyz: lengths!(1.0e9, 5.0e8, -2.0e8).try_into().unwrap(),
            initial_velocity_xyz: velocities!(1500.0, -800.0, 300.0).try_into().unwrap(),
            mass: mass!(1000.0),
        };

        let bodies = vec![sun, earth, moon, probe];

        let ensemble = EnsembleBuilder::new()
            .add_bodies(bodies.clone())
            .add_integrator(Integrator::default()) //todo add proper tests for this
            .add_ensemble_timestep_multiplier(2.0)
            .add_misc_numerical_params(vec![("Cutoff (km)".to_string(), 10e9f64)])
            .build()
            .unwrap();
        // intentionally not set a phyics config - should be the default one

        let correct_ensemble = Ensemble {
            size: 4,
            bodies,
            integrator: Integrator::default(),
            physics_config: PhysicsConfig::default(),
            x_coords: lengths!(0.0, 149600000000.0, 149984400000.0, 1000000000.0),
            y_coords: lengths!(0.0, 0.0, 0.0, 500000000.0),
            z_coords: lengths!(0.0, 0.0, 0.0, -200000000.0),
            x_velocities: velocities!(0.0, 0.0, 0.0, 1500.0),
            y_velocities: velocities!(0.0, 29780.0, 30802.0, -800.0),
            z_velocities: velocities!(0.0, 0.0, 0.0, 300.0),
            x_accelerations: accelerations!(0.0, 0.0, 0.0, 0.0),
            y_accelerations: accelerations!(0.0, 0.0, 0.0, 0.0),
            z_accelerations: accelerations!(0.0, 0.0, 0.0, 0.0),
            masses: masses!(1.989e30, 5.972e24, 7.342e22, 1000.0),
            ensemble_timestep_multiplier: 2.0,
            misc_numerical_params: vec![("Cutoff (km)".to_string(), 10e9f64)]
        };

        assert_eq!(ensemble, correct_ensemble);
    }

    #[test]
    fn test_duplicate_body_id_rejected() {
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
            id: 1,
            flags: vec![3],
            initial_position_xyz: lengths!(1.496e11 + 3.844e8, 0.0, 0.0).try_into().unwrap(), // Earth distance + lunar distance
            initial_velocity_xyz: velocities!(0.0, 29780.0 + 1022.0, 0.0).try_into().unwrap(), // Earth velocity + lunar orbital velocity
            mass: mass!(7.342e22),
        };

        let bodies = vec![sun, earth, moon];

        let ensemble = EnsembleBuilder::new()
            .add_bodies(bodies.clone())
            .add_integrator(Integrator::default()) //todo add proper tests for this
            .build();

        assert_eq!(
            ensemble,
            Err("Failed to build ensemble - duplicate IDs found".to_string())
        )
    }
}
