use uom::si::f64::{Length, Mass, Force};

use super::constants::{G, GravitationalConstant};

#[allow(non_snake_case)]
#[derive(Debug)]
pub struct PhysicsConfig {
    gravitational_constant: GravitationalConstant,
    forcelaw: fn(&PhysicsConfig, &Mass, &Mass, &Length) -> Force,
    // todo! using a funciton pointer probably isn't optimal here - instead either use a unit struct with an implementation, or use a trait with a default implementation?
}

pub trait PhysicsConfigTrait {
    //fn distance(); // should calculate the distance between two objects 
    fn force(&self, m1: &Mass, m2: &Mass, r: &Length) -> Force; //calculates the force between two objects
}
impl PhysicsConfigTrait for PhysicsConfig {
    // to get the force, call the function force implemented for physics configs. The implementation calls the forcelaw function stored as a field of the physics config
    fn force(&self, m1: &Mass, m2: &Mass, r: &Length) -> Force {
        (self.forcelaw)(self, m1, m2, r)
    }
}
impl Default for PhysicsConfig {
    fn default() -> Self {

        #[inline(always)]
        fn standard_newtonian_gravitation(config: &PhysicsConfig, m1: &Mass, m2: &Mass, r: &Length) -> Force {
            //let unit = uom::si::f64::Length::new::<uom::si::length::meter>(1.0);
            config.gravitational_constant.clone() * *m1 * *m2 / (*r * *r )
        }

        PhysicsConfig { gravitational_constant: G, forcelaw: standard_newtonian_gravitation}
    }
}


// the function pointer for the forcelaw function isn't stable across codegen units so may randomly make the partialeq derived naturally fail. 
// therefore have to write manually to leave it out
impl PartialEq for PhysicsConfig {
    fn eq(&self, other: &Self) -> bool {
        self.gravitational_constant == other.gravitational_constant
    }
}