// universe - overarching container, runs a simulation object. you build the universe and pass it a simulation object which it then runs using the ensembles inside
use super::*;

pub mod ensemble;
use ensemble::*;
pub mod simulation;
use simulation::*;
pub mod body;
pub mod ensemble_builder;
use std::{fs::File, io::{BufWriter, Write}};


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
        let mut positions = vec![];
        
        while global_time < self.simulation.end_t {
            self.ensembles
                .iter_mut()
                .for_each(|ensemble| {
                    ensemble.step(&self.simulation.global_timestep);
                    // println!("Ensemble x_coords: {:#?}", ensemble.x_coords);
                    // println!("Ensemble y_coords: {:#?}", ensemble.y_coords);
                    // println!("Ensemble z_coords: {:#?}", ensemble.z_coords);
                    // println!("")
                    for idx in 0..ensemble.bodies.len() {
                        let name = &ensemble.bodies[idx].name;
                        let body_location = (ensemble.x_coords[idx], ensemble.y_coords[idx], ensemble.z_coords[idx]);
                        positions.push((name.clone(), body_location, global_time));
                        //println!("Body: {name}, coords: {:#?}, timestamp: {:#?}", body_location, global_time)
                    }
                });

            global_time += self.simulation.global_timestep;
            //println!("{:#?}", global_time)
            
        }
        let file = File::create("visualise/output.txt").unwrap();
        let mut writer = BufWriter::new(file);

        for item in positions {
            //println!("Body: {}, coords: {:#?}, timestamp: {:#?}", item.0, item.1, item.2);
            writeln!(
                writer,
                "({:#?}, {:#?}, {:#?})",
                item.0, item.1, item.2
            )
            .unwrap();
        }

    }
}


