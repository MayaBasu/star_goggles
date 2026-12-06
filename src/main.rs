use crate::uvex::io::{psf_directory_loader, Verbosity};
use crate::uvex::uvex::{init_config, to_yaml, FUVConfig};

mod engine;
mod uvex;

fn main() {
    psf_directory_loader("/Users/mayabasu/Desktop/uvex/FUV_PSF",Verbosity::AbsolutelyEverything);
    init_config()
}
