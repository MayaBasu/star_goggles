use crate::uvex::io::{psf_directory_loader, Verbosity};
use crate::uvex::uvex::{init_config, to_yaml, FUVConfig};

mod engine;
mod uvex;

fn main() {
    let psfs = psf_directory_loader("/Users/mayabasu/Desktop/uvex/NUV_PSF",Verbosity::AbsolutelyEverything);
    println!("ooooooh hashy");
    //println!("{:?} ",psfs.get(&[0,0]));

    init_config()
}
