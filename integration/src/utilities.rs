use uom::si::f64::Length;

use super::*;

// takes the soa form of quantities in 3 components and an index, returns the 3-tuple corresponding to the components for a single body/index
#[inline(always)]
pub fn get_3_vector<'a, T>(idx: usize, x_vals: &'a Vec<T>, y_vals: &'a Vec<T>, z_vals: &'a Vec<T>) -> [&'a T; 3] {
    [&x_vals[idx], &y_vals[idx], &z_vals[idx]]
}

#[inline(always)]
pub fn get_3_vector_mut<'a, T>(idx: usize, x_vals: &'a mut Vec<T>, y_vals: &'a mut Vec<T>, z_vals: &'a mut Vec<T>) -> [&'a mut T; 3] {
    [&mut x_vals[idx], &mut y_vals[idx], &mut z_vals[idx]]
}


// returns the (non-unit) separation vector in the direction from the point at id1 in the coord vectors to the point at id2
pub fn separation_vector(id1: usize, id2: usize, x_coords: &mut Vec<Length>, y_coords: &mut Vec<Length>, z_coords: &mut Vec<Length>) -> [Length; 3] {
    let pos1 = get_3_vector(id1, x_coords, y_coords, z_coords);
    let pos2 = get_3_vector(id2, x_coords, y_coords, z_coords);

    // r_{1->2} = r_2 - r_1
    //todo! figure out how to remove clones
    let separation_vector = [pos2[0].clone() - pos1[0].clone(), pos2[1].clone() - pos1[1].clone(), pos2[2].clone() - pos1[2].clone()];
    separation_vector
}

pub fn separation_unit_vector_with_units(id1: usize, id2: usize, x_coords: &mut Vec<Length>, y_coords: &mut Vec<Length>, z_coords: &mut Vec<Length>) -> [Length; 3] {
    let pos1 = get_3_vector(id1, x_coords, y_coords, z_coords);
    let pos2 = get_3_vector(id2, x_coords, y_coords, z_coords);

    // r_{1->2} = r_2 - r_1
    //todo! figure out how to remove clones
    let separation_vector = [pos2[0].clone() - pos1[0].clone(), pos2[1].clone() - pos1[1].clone(), pos2[2].clone() - pos1[2].clone()];
    let mag = (separation_vector[0] * separation_vector[0] + separation_vector[1] * separation_vector[1] + separation_vector[2] * separation_vector[2]).sqrt().value;
    
    [
        separation_vector[0] / mag,
        separation_vector[1] / mag,
        separation_vector[2] / mag
    ]
}

pub fn separation_unit_vector(id1: usize, id2: usize, x_coords: &mut Vec<Length>, y_coords: &mut Vec<Length>, z_coords: &mut Vec<Length>) -> [f64; 3] {
    let pos1 = get_3_vector(id1, x_coords, y_coords, z_coords);
    let pos2 = get_3_vector(id2, x_coords, y_coords, z_coords);

    // r_{1->2} = r_2 - r_1
    //todo! figure out how to remove clones
    let separation_vector = [pos2[0].clone() - pos1[0].clone(), pos2[1].clone() - pos1[1].clone(), pos2[2].clone() - pos1[2].clone()];
    let mag = (separation_vector[0] * separation_vector[0] + separation_vector[1] * separation_vector[1] + separation_vector[2] * separation_vector[2]).sqrt();
    
    [
        (separation_vector[0] / mag).value,
        (separation_vector[1] / mag).value,
        (separation_vector[2] / mag).value
    ]
}

// takes the id of two points, returns the magnitude of the separation vector between them
pub fn distance(id1: usize, id2: usize, x_coords: &mut Vec<Length>, y_coords: &mut Vec<Length>, z_coords: &mut Vec<Length>) -> Length {
    let separation = separation_vector(id1, id2, x_coords, y_coords, z_coords);
    let dist = (separation[0] * separation[0] + separation[1] * separation[1] + separation[2] * separation[2]).sqrt();
    dist
}