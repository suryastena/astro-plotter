use super::*;

// creates a vector of lengths - CAUTION: ALWAYS USES METRES
#[macro_export]
macro_rules! lengths {
    ($( $x:expr ),*) => {
        {
            let mut lengths_vec = Vec::new();
            $(
                lengths_vec.push(uom::si::f64::Length::new::<uom::si::length::meter>($x)); // todo - change hardcoded to feature gate for precision of numerical
            )*
            lengths_vec
        }
    };
}

// I am lazy and proud
// CAUTION: ALWAYS IN METRES
#[macro_export]
macro_rules! length {
    ($x:expr) => {
        uom::si::f64::Length::new::<uom::si::length::meter>($x)
    };
}

// CAUTION: INTERPRETS AS ms^-1
#[macro_export]
macro_rules! velocities {
    ($( $x:expr ),*) => {
        {
            let mut velocities_vec = Vec::new();
            $(
                velocities_vec.push(uom::si::f64::Velocity::new::<uom::si::velocity::meter_per_second>($x));
            )*
            velocities_vec
        }
    };
}

// CAUTION: INTERPRETS AS ms^-1
#[macro_export]
macro_rules! velocity {
    ($x:expr) => {
        uom::si::f64::Velocity::new::<uom::si::velocity::meter_per_second>($x)
    };
}

// CAUTION: INTERPRETS AS ms^-2
#[macro_export]
macro_rules! accelerations {
    ($( $x:expr ),*) => {
        {
            let mut accelerations = Vec::new();
            $(
                accelerations.push(uom::si::f64::Acceleration::new::<uom::si::acceleration::meter_per_second_squared>($x));
            )*
            accelerations
        }
    };
}

// CAUTION: INTERPRETS AS kg
#[macro_export]
macro_rules! masses {
    ($( $x:expr ),*) => {
        {
            let mut masses = Vec::new();
            $(
                masses.push(uom::si::f64::Mass::new::<uom::si::mass::kilogram>($x));
            )*
            masses
        }
    };
}

// CAUTION: INTERPRETS AS kg
#[macro_export]
macro_rules! mass {
    ($x:expr) => {
        uom::si::f64::Mass::new::<uom::si::mass::kilogram>($x)
    };
}

// CAUTION: INTERPRETS AS seconds
#[macro_export]
macro_rules! time {
    ($x:expr) => {
        uom::si::f64::Time::new::<uom::si::time::second>($x)        
    };
}
