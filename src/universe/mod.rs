// universe - overarching container, runs a simulation object. you build the universe and pass it a simulation object which it then runs using the ensembles inside
use super::*;

pub mod ensemble;
use ensemble::*;
pub mod simulation;
use simulation::*;
pub mod body;
pub mod ensemble_builder;
pub mod physics_config;

use uom::si::{f64::{*, Force}, length, time::second, velocity};

pub struct Universe {
    ensembles: Vec<Ensemble>, // a universe contains multiple ensembles. Each ensemble contains its own integrator and physics and particles
    simulation: Simulation,
}

pub trait UniverseTrait {
    fn run_simulation(&self); //placeholder
}

impl Universe {
    pub fn default() -> Self {
        Universe {
            ensembles: vec![],
            simulation: Simulation::default(),
        }
    }

    pub fn new(ensembles: Vec<Ensemble>, simulation: Simulation) -> Self {
        Universe {
            ensembles,
            simulation,
        }
    }
}

impl UniverseTrait for Universe {
    fn run_simulation(&self) {
        let mut global_time: Time = self.simulation.start_t;
        while global_time < self.simulation.end_t {
            self.ensembles
                .iter()
                .for_each(|ensemble| ensemble.step(&self.simulation.global_timestep));
            global_time += self.simulation.global_timestep;
            println!("{:#?}", global_time)
        }
    }
}
