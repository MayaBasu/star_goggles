use rand::distr::Distribution;
use crate::engine::computation;
use crate::uvex::io::{psf_directory_loader2, Verbosity};
use crate::uvex::io::Verbosity::AbsolutelyEverything;
use crate::uvex::table_reader::catalog_reader;
use crate::uvex::uvex::{init_config, to_yaml, FUVConfig};

mod engine;
mod uvex;

/*
Notes: for ~1mil sources, sorting sorces by y level improves
run time by about half

to try: memory mapping the canvas

 */


fn main() {
   // catalog_reader("/Users/mayabasu/Desktop/ubercat_persei_inputs_2026_10_15_intref.fits", Verbosity::AbsolutelyEverything);
    //let psfs = psf_directory_loader("/Users/mayabasu/Desktop/uvex/NUV_PSF",Verbosity::AbsolutelyEverything);
    //println!("ooooooh hashy");
    //println!("{:?} ",psfs.get(&[0,0]));

    //init_config()
    let psfs = psf_directory_loader2("/Users/mayabasu/Desktop/uvex/NUV_PSF",10,Verbosity::AbsolutelyEverything);
    let loc = rand_distr::Uniform::new(-1.5,1.5).unwrap();
    let mut rng = rand::rng();
    let mut points = Vec::new();
    for i in (0..1000000){
        let x = loc.sample(&mut rng);
        let y = loc.sample(&mut rng);
        points.push([x,y])
    }
    computation::psf_grid(psfs,4196,4196,AbsolutelyEverything,points)

}
