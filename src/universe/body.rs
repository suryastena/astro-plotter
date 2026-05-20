use super::*;




// Overall should be implementing SoA approach rather than AoS, however we may still wish to keep hold of a particular body reference
// This index defines the index in arrays like x_coords and y_coords and x_velocities etc that uniquely correspond to this body
#[derive(Debug, PartialEq, Clone)]
pub struct Body {
    pub name: String,
    pub id: usize, //this is used to identify the body for retrieval - it is NOT the index of where it appears in the arrays in the ensemble
    pub flags: Vec<usize>, //currently unused

    pub initial_position_xyz: [Length; 3],
    pub initial_velocity_xyz: [Velocity; 3], //these need to be like destructured in the build part of the builder pattern
    pub mass: Mass,
}
