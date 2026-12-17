use std::collections::HashMap;
use uvex_fitrs::Fits;
use rand::distr::Distribution;
use uvex_fitrs::Hdu;
use crate::engine::data_processing::{find_interpolation_coefficients_2d, fit_2d_grid, Grid};
use crate::engine::effects::Effect;
use crate::engine::engine_config::Data;
use crate::engine::spectra::Spectrum;
use crate::uvex::io::{PsfGrid, Verbosity};
use crate::uvex::uvex_config::DETECTOR_PIXELS;

pub struct Splat{
    pub x: usize, //location in pixel units from 0,0, (from corner of pixel)
    pub y: usize,
    pub data: Vec<Vec<f64>>, //TODO future target for unwrapping
    pub data_size: [usize;2]

}
type Splats = HashMap<usize, Vec<Splat>>;

impl Splat{
    pub fn hash_splats_by_y(splats:Vec<Splat>)->Splats{
        /*
        Sorts a vector of splats into a hashmap of splats
        with keys equal to the y position of the splat
         */
        let mut hash = HashMap::new();
        for splat in splats{
            match hash.get_mut(&splat.y){
                None => {hash.insert(splat.y,vec![splat]);}
                Some(v) => {v.push(splat)}
            }
        }
        hash
    }
    pub fn largest_splat_height(splats: Splats){
        /*
        Find the largest height of all splats in a Splats HashMap
         */
        //TODO

    }

    pub fn random(num: usize)->Splats{
        let mut splats = Vec::new();
        let pos = rand_distr::Uniform::new(0,4096).unwrap();
        let data = rand_distr::Uniform::new(0.0,0.5).unwrap();
        let mut rng = rand::rng();

        for i in (0..num){
            let x = pos.sample(&mut rng);
            let y = pos.sample(&mut rng);
            let mut data: Vec<Vec<f64>> = (0..16).map(|_|{
                (0..16).map(|_|data.sample(&mut rng)).collect()}).collect();
            splats.push(Splat{
                x,
                y,
                data,
                data_size: [16,16],
            })

        }
        Self::hash_splats_by_y(splats)
    }

    pub fn random2(num: usize)->Vec<Splat>{
        let mut splats = Vec::new();
        let pos = rand_distr::Uniform::new(0,4096).unwrap();
        let data = rand_distr::Uniform::new(0.0,0.5).unwrap();
        let mut rng = rand::rng();

        for i in (0..num){
            let x = pos.sample(&mut rng);
            let y = pos.sample(&mut rng);
            let mut data: Vec<Vec<f64>> = (0..16).map(|_|{
                (0..16).map(|_|data.sample(&mut rng)).collect()}).collect();
            splats.push(Splat{
                x,
                y,
                data,
                data_size: [16,16],
            })

        }
        splats
    }


}
pub fn splatter(splats:Splats,rows: usize, columns: usize, verbosity: Verbosity){
    let time = std::time::Instant::now();

    let mut canvas: Vec<Vec<f64>> = (0..rows).map(|_|{
        (0..columns).map(|_|0.0).collect()}).collect();

    (0..rows).for_each(|y|{
        if y%1000 == 0{
            verbosity.differ(&format!("Done {:?} rows",y),"");
        }
        let splats = match splats.get(&y){
            None => {}
            Some(splats) => {
                for splat in splats{
                    for local_y in (0..splat.data_size[1]){
                        for local_x in (0..splat.data_size[0]){
                            canvas[y + local_y][splat.x + local_x] += splat.data[local_y][local_x]
                        }
                    }
                }
            }
        };

    });
    println!("sum i s {:?}, time is {:?}", canvas.iter().flatten().sum::<f64>(),time.elapsed().as_millis());
    let shape = [rows,columns];

    let primary_hdu = Hdu::new(&shape,canvas.iter().flatten().map(|x|*x).collect::<Vec<f64>>());

    Fits::create("/Users/mayabasu/Desktop/test.fits", primary_hdu).expect(
        &format!("Failed to write data to FITS at "));
}



pub fn splatter2(splats:Vec<Splat>,rows: usize, columns: usize, verbosity: Verbosity){
    let time = std::time::Instant::now();

    let mut canvas: Vec<Vec<f64>> = (0..rows).map(|_|{
        (0..columns).map(|_|0.0).collect()}).collect();

    splats.iter().for_each(|splat|{
        let y = splat.y;
        if y%1000 == 0{
            //verbosity.differ(&format!("Done {:?} rows",y),"");
        }

            for local_y in (0..splat.data_size[1]){
                for local_x in (0..splat.data_size[0]){
                    canvas[y + local_y][splat.x + local_x] += splat.data[local_y][local_x]
                }
            }
    });
    println!("sum i s {:?}, time is {:?}", canvas.iter().flatten().sum::<f64>(),time.elapsed().as_millis());
    let shape = [rows,columns];

    let primary_hdu = Hdu::new(&shape,canvas.iter().flatten().map(|x|*x).collect::<Vec<f64>>());

    Fits::create("/Users/mayabasu/Desktop/test.fits", primary_hdu).expect(
        &format!("Failed to write data to FITS at "));
}


pub fn psf_grid(grid:PsfGrid,rows: usize, columns: usize, verbosity: Verbosity, points:Vec<[f64;2]>){
    let mut poiny_hashy = HashMap::new();
    /*
    hash the points into rows, sorted by y value.
    By reducing the amount by which we need to jump around in memory, we improve runtime by a factor of 2
     */
    for point in points{
        let y_index = point[1].floor() as usize;
        match poiny_hashy.get_mut(&y_index){
            None => { poiny_hashy.insert(y_index, vec![point]);}
            Some(v) => {v.push(point)}
        }
    }



    let time = std::time::Instant::now();



    let mut canvas: Vec<Vec<f64>> = (0..rows).map(|_|{
        (0..columns).map(|_|0.0).collect()}).collect();

    (0..rows).for_each(|y|{
        if y%1000 == 0{
            verbosity.differ(&format!("Done {:?} rows",y),"");
        }
        let points = match poiny_hashy.get(&y){
            None => {}
            Some(points) => {
                for point in points{

                    let coefficients = find_interpolation_coefficients_2d(&grid.grid_x,&grid.grid_y,&point);
                    for coeff in coefficients{
                       // println!(" coiffys {:?}", coeff);
                        let psf_t = grid.data.get(&[coeff.0,coeff.1]).unwrap();//TODO
                        let psf = &psf_t.0;
                        let location = psf_t.1;
                        let x = (((location[0])/70.)*2000.).floor() as usize + 2000;
                        let y = (((location[1])/70.)*2000.).floor() as usize + 2000;
                        for local_y in (0..7){
                            for local_x in (0..7){
                                canvas[y + local_y][x + local_x] += psf.get(&[0,0]).unwrap()[local_y][local_x]
                            }
                        }

                    }

                }
            }
        };

    });
    println!("sum i s {:?}, time is {:?}", canvas.iter().flatten().sum::<f64>(),time.elapsed().as_secs());
    let shape = [rows,columns];

    let primary_hdu = Hdu::new(&shape,canvas.iter().flatten().map(|x|*x).collect::<Vec<f64>>());

    Fits::create("/Users/mayabasu/Desktop/test.fits", primary_hdu).expect(
        &format!("Failed to write data to FITS at "));
}

