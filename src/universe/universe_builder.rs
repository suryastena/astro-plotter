#[derive(Default, Debug)]
pub struct UniverseBuilder {
    physics_config: PhysicsConfig,
    ensembles: Vec<Ensemble>,
    simulation: Simulation,
}


    pub fn add_simulation(mut self, simulation: Simulation) -> Self {
        self.simulation = simulation;
        self
    }


    pub fn add_physics_config(mut self, physics_config: PhysicsConfig) -> Self {
        self.physics_config = physics_config;
        self
    }