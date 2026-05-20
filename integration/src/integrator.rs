use super::{*, integrators::euler_integrator::*};



#[derive(Debug, PartialEq)]
pub enum Integrator {
    Euler(EulerIntegrator),
}

pub trait IntegratorTrait {
    fn step(&self, dt: &Time) ;
}


impl Default for Integrator {
    fn default() -> Self {
        Integrator::Euler(EulerIntegrator::default())
    }
}

impl IntegratorTrait for Integrator {
    fn step(&self, dt: &Time) {
        match self {
            Integrator::Euler(integrator) => integrator.step(dt),
        }
    }
}