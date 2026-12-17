use std::collections::HashMap;
use std::vec::IntoIter;
use serde::Deserialize;
use uvex_fitrs::{Fits, Hdu};
use crate::engine::computation::Splat;
use crate::uvex::io::{PsfGrid, Verbosity};

pub struct Detector{
    rows:usize,
    columns:usize,
}

pub struct Input{
    detector: Detector,
    x: Vec<f64>,
    y: Vec<f64>,
    weights: Vec<Vec<f64>>, //TODO: change to custom type with units
    psf_grid: ,
    scale: usize,
}



pub fn run(input:Input, detector:Detector, verbosity: Verbosity){
    //start a timer
    let time = std::time::Instant::now();
    //create an array of 0's
    let mut canvas: Vec<Vec<f64>> = (0..detector.rows).map(|_|{
        (0..detector.columns).map(|_|0.0).collect()}).collect();
    /*
    Sort the points into a hash map based on their y position.
    By iterating through the hash map keys instead of each point in whatever order it is
    in the input object, we generate ~2X speed up for ~1 mil sources
     */
    let mut hashed_input = HashMap::new();
    for i in 0..input.y.len(){
        //For each point, locate the x and y pixel coordinates
        let x:f64 = input.x[i];
        let y:f64 = input.y[i];
        //Locate the smallest x and y pixel position effected by this point source
        let x_int = x.floor();
        let y_int = y.floor();
        /*
        Compute the subpixel offset of the point
         */
        let j = ((0.5-(y-y_int))*input.scale as f64).floor() as usize;
        let i = ((0.5-(y-y_int))*input.scale as f64).floor() as usize;
        //add this data to the hash map
        let data = (x,y,i,j, input.weights[i]);
        let y = y_int as usize;
        match hashed_input.get_mut(&y){
            None => {hashed_input.insert(y, vec![data]);},
            Some(v) => {v.push(data)}
        }
    }

    (0..detector.rows).for_each(|row|{
        if row %1000 == 0{
            verbosity.differ(&format!("Done {:?} rows", row), "");
        }
        /*
        Use the hash map to get all of the points with y position equal to this current row
         */
        match hashed_input.get(&row){
        None => {}
        Some(points) => {
            for point in points {
                for psf_grid in input.psf_grids{
                    for splat in interp

                    for local_y in (0..point.data_size[1]){
                        for local_x in (0..point.data_size[0]){
                            canvas[row + local_y][point.x + local_x] += point.data[local_y][local_x]
                        }
                    }



                }

            }

            }
        }

    });






    let primary_hdu = Hdu::new(&shape,canvas.iter().flatten().map(|x|*x).collect::<Vec<f64>>());

    Fits::create("/Users/mayabasu/Desktop/test.fits", primary_hdu).expect(
        &format!("Failed to write data to FITS at "));
}
