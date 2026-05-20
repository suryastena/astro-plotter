use std::marker::PhantomData;

use super::*; 
use uom::{
    si::{
        ISQ,
        SI,
        Quantity,
        mass::kilogram,
        length::meter,
        time::second
    },
    typenum::{
        P3,
        N1,
        N2,
        Z0
    }
};


pub type GravitationalConstant = Quantity<
    ISQ<P3, N1, N2, Z0, Z0, Z0, Z0>,
    SI<f64>,
    f64    
>;

pub const G: GravitationalConstant = Quantity {
    dimension: PhantomData,
    units: PhantomData,
    value: 6.674_30e-11,
};

