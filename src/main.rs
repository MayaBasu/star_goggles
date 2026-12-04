use crate::data_processing::{bin_up_1d, Grid};

pub mod effects;
pub mod io;
pub mod deep_config;
pub mod spectra;
pub mod data_processing;


fn main() {
    let grid = Grid::new(-6.,0.,6);

    let vec = bin_up_1d(grid,3.0,0.0);
    println!("{:?}",vec)
}
