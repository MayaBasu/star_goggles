use std::collections::HashMap;
use crate::engine::data_processing::{find_interpolation_coefficients_2d, fit_2d_grid, Grid};
use crate::engine::effects::Effect;
use crate::engine::engine_config::Data;
use crate::engine::spectra::Spectrum;
use crate::uvex::uvex_config::DETECTOR_PIXELS;

pub struct Splat{
    pub x: usize, //location in pixel units from 0,0, (from corner of pixel)
    pub y: usize,
    pub sub_splats: Vec<SubSplat>
}

pub struct SubSplat{
    magnitude: f64, //in photons per second
    splat_shape: Vec<f64>,
}

impl Splat{
    pub fn hash_splats(splats:Vec<Splat>)->HashMap<usize,Splat>{
        let mut hash = HashMap::new();
        for splat in splats{
            hash.insert(splat.y, splat);
        }
        hash
        
    }
    
}

