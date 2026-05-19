


#[allow(non_snake_case)]
#[derive(Debug)]
pub struct PhysicsConfig {
    
    G: f64
}

pub trait PhysicsConfigTrait {
    fn distance(); // should calculate the distance between two objects 
    fn force(); //calculates the force between two objects
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        PhysicsConfig { G: 6.67430e-11 }
    }
}