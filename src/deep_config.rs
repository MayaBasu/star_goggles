/*
Most people should not need to fiddle with these parameters.
 */
//By making the detector size a constant, we can work with
//arrays instead of vectors. 4096 is the number of pixels for the UVEX detectors
pub const DETECTOR_PIXELS:usize = 4096;
//linear wavelength sampling used for computation in the format
// start (Angstroms) - stop (Angstroms) in WAVE_STEPS steps
pub const WAVE_START:f64 = 1000.; //Angstroms
pub const WAVE_STOP:f64 = 10000.;//Angstroms
pub const WAVE_STEPS:usize = 10000;
pub const WAVE_STEP:f64 = (WAVE_STOP-WAVE_START)/WAVE_STEPS as f64;
//Data type used for computation, could be f32 or f64
//TODO:currently changing this to f32 will probably break some tests
pub type Data = f64;
/*
SIMD optimization on/off, LANES = #of lanes used for SIMD.
 */
pub const USE_SIMD:bool = true;
pub const LANES:usize = 16;
//wavelength precision of input files, in angstroms
pub const WAVE_TOL:f64 = 0.00001;


