/*
Most people should not need to fiddle with these parameters.
 */


/*
Polychromatic wavelength configuration
 */

pub const NUV_BANDS:[f64;7] = [0., 270., 300.,400.,500.,700.,1000.];

/*
CALDB configuration
 */
pub const MIRROR: &'static str =  "mirror_reflectivity.dat";
pub const DICHROIC: &'static str =  "UVIM_dichroic_response.dat";
pub const FUV_FILTER: &'static str ="UVIM_FUV_filter_response.dat";
pub const NUV_FILTER: &'static str ="UVIM_NUV_filter_response.dat";
pub const CONTAMINATION: &'static str = "UVIM_NUV_contamination.dat";


//By making the detector size a constant, we can work with
//arrays instead of vectors. 4096 is the number of pixels for the UVEX detectors
pub const DETECTOR_PIXELS:usize = 4096;
pub const NUM_DETECTORS:usize = 9;







