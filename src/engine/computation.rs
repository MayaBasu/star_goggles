use crate::engine::effects::Effect;
use crate::engine::engine_config::Data;
use crate::engine::spectra::Spectrum;

pub struct ComputationUnit{
    matrix_shape: [usize;2],
    point_sources: Vec<([f64;2],usize, f64)>,
    spectra: Vec<Spectrum<Data>>,
    
    effects: Vec<Effect>
}

