use crate::integrator::{Integrator, IntegratorTrait};
use super::*;

#[derive(Debug, PartialEq)]
pub struct EulerIntegrator{}

impl IntegratorTrait for EulerIntegrator {
    fn step(&self, dt: &Time) {
        
    }
}

impl Default for EulerIntegrator {
    fn default() -> Self {
        EulerIntegrator {  }
    }
}