use crate::uvex::io::{psf_directory_loader, Verbosity};
use crate::uvex::table_reader::catalog_reader;
use crate::uvex::uvex::{init_config, to_yaml, FUVConfig};

mod engine;
mod uvex;

fn main() {
    catalog_reader("/Users/mayabasu/Desktop/ubercat_persei_inputs_2026_10_15_intref.fits", Verbosity::AbsolutelyEverything);
    //let psfs = psf_directory_loader("/Users/mayabasu/Desktop/uvex/NUV_PSF",Verbosity::AbsolutelyEverything);
    //println!("ooooooh hashy");
    //println!("{:?} ",psfs.get(&[0,0]));

    //init_config()
}
