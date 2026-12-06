use std::fs::File;
use std::io::Write;
use std::iter::FlatMap;
use serde::{Serialize, Deserialize};
use crate::uvex::uvex::Toggle::{off, on};




pub fn init_config(){
    let fuv_config = FUVConfig::default();
    to_yaml(fuv_config,"src/uvex/configurations/fuv_config.yaml","\
    #FUV configuration file \n \n");
    let nuv_config = NUVConfig::default();
    to_yaml(nuv_config,"src/uvex/configurations/nuv_config.yaml",
            "\
    #NUV configuration file \n \n");
    let caldb_config = CALDBConfig::default();
    to_yaml(caldb_config,"src/uvex/configurations/caldb_config.yaml",
    "#CALDB configuration file \n \n")

}

pub fn to_yaml<T: Serialize>(config:T, path:&str, preamble:&str){
    let mut file = File::create(path).expect("Failed to open file for serialization");
    let yaml = serde_yaml::to_string(&config).expect("Serialization failed");
    file.write_all(preamble.as_bytes()).expect("Failed to write preamble");
    file.write_all(&yaml.as_bytes()).expect(&format!("failed to write to file {:?}", path));
}

#[derive(Serialize,Deserialize)]
pub enum Toggle{
    on,
    off
}
#[derive(Serialize,Deserialize)]
pub struct FUVConfig{
    caldb:String,

    fuv_psf_directory:String,

    vinietting: (Toggle,f64),
    vinietting_map: (Toggle, String),

    dark_current: (Toggle, f64),
    dark_current_map:  (Toggle, String),

    read_noise: (Toggle, f64),
    read_noise_map: (Toggle, String),

    dead_pixel_map: (Toggle, String),

    psf_blur: (Toggle, f64),
}
impl Default for FUVConfig{
    fn default() -> Self{
        Self {
            caldb: "/Users/mayabasu/Desktop/scopesim".to_string(),
            fuv_psf_directory: "/Users/mayabasu/Desktop/uvex/FUV_PSF".to_string(),

            vinietting: (on, 0.75),
            vinietting_map: (off, "/Users/mayabasu/Desktop/uvex/vinietting/FUV_vignetting_model_4096.fits".to_string()),

            dark_current: (on, 0.001),
            dark_current_map: (on, "/Users/mayabasu/Desktop/uvex/detector_effects/fuv_dark_current".to_string()),

            read_noise:(on,3.0 ),
            read_noise_map: (off, "/Users/mayabasu/Desktop/uvex/detector_effects/fuv_read_noise".to_string()),

            dead_pixel_map: (on, "/Users/mayabasu/Desktop/uvex/detector_effects/fuv_dead_pixels".to_string()),

            psf_blur: (on, 3.0),

        }
    }
}
#[derive(Serialize,Deserialize)]
pub struct NUVConfig{
    caldb:String,
    nuv_psf_wavelengths:Vec<f64>,
    nuv_psf_directories:Vec<String>,
    nuv_flatfield_illumination: (Toggle, String),
    nuv_read_noise: (Toggle, String),
    nuv_dark_current:  (Toggle, String),
    nuv_dead_pixels: (Toggle, String),
    psf_blur: (Toggle, f64),
}
impl Default for NUVConfig{
    fn default() -> Self{
        Self {
            caldb: "/Users/mayabasu/Desktop/scopesim".to_string(),
            nuv_psf_wavelengths: vec![0.0],
            nuv_psf_directories: vec!["/Users/mayabasu/Desktop/uvex/FUV_PSF".to_string()],
            nuv_flatfield_illumination: (on, "/Users/mayabasu/Desktop/uvex/vinietting/FUV_vignetting_model_4096.fits".to_string()),
            nuv_read_noise: (on, "/Users/mayabasu/Desktop/uvex/detector_effects/fuv_read_noise".to_string()),
            nuv_dark_current: (on, "/Users/mayabasu/Desktop/uvex/detector_effects/fuv_dark_current".to_string()),
            nuv_dead_pixels: (on, "/Users/mayabasu/Desktop/uvex/detector_effects/fuv_dead_pixels".to_string()),
            psf_blur: (on, 3.0),
        }
    }
}

#[derive(Serialize,Deserialize)]
pub struct CALDBConfig{
    mirror: (String,String),
    fuv_dichroic: (String,String),
    nuv_dichroic: (String,String),

    fuv_filter: (String,String),
    nuv_filter: (String,String),

    fuv_contamination: (String,String),
    nuv_contamination: (String,String),

}

impl Default for CALDBConfig{
    fn default() -> Self {
        Self{
            mirror: ("mirror_reflectivity.dat".to_string(),"reflection".to_string()),

            fuv_dichroic: ("UVIM_dichroic_response.dat".to_string(), "reflection".to_string()),
            nuv_dichroic: ("UVIM_dichroic_response.dat".to_string(), "transmission".to_string()),

            fuv_filter: ("UVIM_FUV_filter_response.dat".to_string(), "transmission".to_string()),
            nuv_filter: ("UVIM_FUV_filter_response.dat".to_string(), "transmission".to_string()),

            nuv_contamination: ("UVIM_NUV_contamination.dat".to_string(), "transmission".to_string()),
            fuv_contamination: ("UVIM_NUV_contamination.dat".to_string(), "transmission".to_string()),

        }
    }
}

