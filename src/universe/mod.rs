// universe - overarching container, runs a simulation object. you build the universe and pass it a simulation object which it then runs using the ensembles inside
use super::*;

pub mod ensemble;
use ensemble::*;
pub mod simulation;
use simulation::*;
pub mod body;
pub mod ensemble_builder;


use uom::si::{f64::{*, Force}, length, time::second, velocity};

pub struct Universe {
    ensembles: Vec<Ensemble>, // a universe contains multiple ensembles. Each ensemble contains its own integrator and physics and particles
    simulation: Simulation,
}

pub trait UniverseTrait {
    fn run_simulation(&mut self); //placeholder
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
    fn run_simulation(&mut self) {
        let mut global_time: Time = self.simulation.start_t;
        while global_time < self.simulation.end_t {
            self.ensembles
                .iter_mut()
                .for_each(|ensemble| {
                    ensemble.step(&self.simulation.global_timestep);
                    println!("Ensemble x_coords: {:#?}", ensemble.x_coords);
                    println!("Ensemble y_coords: {:#?}", ensemble.y_coords);
                    println!("Ensemble z_coords: {:#?}", ensemble.z_coords);
                    println!("")
                });

            global_time += self.simulation.global_timestep;
            //println!("{:#?}", global_time)
            
        }
    }
}
