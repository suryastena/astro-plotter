use crate::{integrator::{Integrator, IntegratorTrait}, physics_config::PhysicsConfigTrait};
use super::{*, physics_config::PhysicsConfig, utilities::{*, separation_vector, get_3_vector, get_3_vector_mut}};
use uom::{ConstZero, si::f64::Force};


// naive n^2 approach of just calculate all forces between all things and do x = x+v*dt and v=v+a*dt, a = a + dt * f/m
#[derive(Debug, PartialEq)]
pub struct EulerIntegrator{}

//really terrible awful implementation this
//todo! also by the time we're computing force for body 1, we've already moved body zero - should collect all and then push 
impl IntegratorTrait for EulerIntegrator {
    fn step(&mut self,
        physics_config: &PhysicsConfig,
        x_coords: &mut Vec<Length>,
        y_coords: &mut Vec<Length>,
        z_coords: &mut Vec<Length>,
        x_velocities: &mut Vec<Velocity>,
        y_velocities: &mut Vec<Velocity>,
        z_velocities: &mut Vec<Velocity>,
        x_accelerations: &mut Vec<Acceleration>,
        y_accelerations: &mut Vec<Acceleration>,
        z_accelerations: &mut Vec<Acceleration>,
        masses: &Vec<Mass>,
        ensemble_timestep_multiplier: &f64,
        global_timestep: &Time,
        misc_numerical_params: &Vec<(String, f64)>,
    ) {
        
        //update idx
        let timestep: Time = *global_timestep * *ensemble_timestep_multiplier;
        for idx in 0..x_coords.len() {

            let mut force_on_1: [Force; 3] = [Force::ZERO; 3];
            let mass_1 = masses[idx];
            

            //calculate the sum of forces on body x
            for idy in 0..x_coords.len() {
                //println!("idx: {idx}, idy: {idy}");
                if idx != idy {             
                    let distance = distance(idx, idy, x_coords, y_coords, z_coords);
                    //println!("dist: {:#?}", distance);
                    let unit_separation = separation_unit_vector(idx, idy, x_coords, y_coords, z_coords);
                    //println!("unit sep: {:#?}", unit_separation);
                    let force_mag = physics_config.force(&masses[idx], &masses[idy], &distance);
                    //println!("force mag: {:#?}\n", force_mag);

                    force_on_1[0] += unit_separation[0] * force_mag;
                    force_on_1[1] += unit_separation[1] * force_mag;
                    force_on_1[2] += unit_separation[2] * force_mag;
                }
            } 

            //println!("force: {:#?}", force_on_1);
            // I think this is the correct order for Euler, start with lowest order first
            let pos_1 = get_3_vector_mut(idx, x_coords, y_coords, z_coords);
            let vel_1 = get_3_vector_mut(idx, x_velocities, y_velocities, z_velocities);
            //let accel_1 = get_3_vector_mut(idx, x_accelerations, y_accelerations, z_accelerations);


            //update position with previous step's velocities, then the velocities with the previous step's accelerations
            *pos_1[0] += *vel_1[0] * timestep;
            *pos_1[1] += *vel_1[1] * timestep;
            *pos_1[2] += *vel_1[2] * timestep;

            // now update velocities with previous acceleration:
            *vel_1[0] += (force_on_1[0] / mass_1) * timestep;
            *vel_1[1] += (force_on_1[1] / mass_1) * timestep;
            *vel_1[2] += (force_on_1[2] / mass_1) * timestep;

            //then update the accels with those calculated from the force at the given moment in time
            //turns out calculating individual accelelerations is kind of pointless here
            //*accel_1[0] = force_on_1[0] / mass_1;
            //*accel_1[1] = force_on_1[1] / mass_1;
            //*accel_1[2] = force_on_1[2] / mass_1;

            //println!("idx {idx}: pos={:?} vel={:?} accel={:?}", 
                //(x_coords[idx], y_coords[idx], z_coords[idx]),
                //(x_velocities[idx], y_velocities[idx], z_velocities[idx]),
                //(x_accelerations[idx], y_accelerations[idx], z_accelerations[idx]),

        }
    }
}







impl Default for EulerIntegrator {
    fn default() -> Self {
        EulerIntegrator {  }
    }
}