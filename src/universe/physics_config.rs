use super::super::{G, GravitationalConstant};


#[allow(non_snake_case)]
#[derive(Debug, PartialEq)]
pub struct PhysicsConfig {
    
    G: GravitationalConstant
}

pub trait PhysicsConfigTrait {
    fn distance(); // should calculate the distance between two objects 
    fn force(); //calculates the force between two objects
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        PhysicsConfig { G }
    }
}