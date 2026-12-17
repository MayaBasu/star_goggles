use std::fmt::{Debug, Formatter};
use super::engine_config::Data;

/*
This module contains functions to linearly interpolate data given on regular
one and two-dimensional grids.

These functions are used when loading in data that needs to be resampled:
1. Spectra and spectral responses are resampled to the wavelength Grid specified in deep_config
    -see "resample_1d_data"
2. 2d effects given on arbitrary grids such as vinietting are resampled to pixel maps
    -see "resample_2d_data"

Additionally, 2d interpolation is needed to determine PSF functions at arbitrary locations on the
detector plane.
 */


//1d Grid struct
pub struct Grid {
    start: f64,
    stop: f64,
    steps: usize,
    points: usize,
    step_size:f64,
}

impl Debug for Grid{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f,"\n min: {:?} \n max: {:?} \n points: {:?} \n step size: {:?}",
        self.start,self.stop, self.points,self.step_size)
    }
}
impl Grid {
    pub fn new(start:f64, stop:f64, steps:usize) -> Grid {
        //By not having the fields of the Grid struct public
        //we force initialization of the struct through this
        //function which allows us to guarantee that the Grid is "valid"
        //meaning stops>stop and steps >0, and points = steps + 1 etc

        //if we instead had:
        //pub struct Grid {
        //   pub start: f64
        //  etc....
        //}
        //initialization through this function would not be enforced as the
        //fields could be directly and independently initialized else where in the engine
        // such as Grid{
        // start:1.0,
        // stop:0.0
        // steps:0
        // etc.. and other invalid shenanigans
        // }


        assert!(!start.is_nan(), "Can not initialize grid with NaN start value");
        assert!(start.is_finite(), "Can not initialize grid with infinite start value");

        assert!(!stop.is_nan(), "Can not initialize grid with NaN stop value");
        assert!(stop.is_finite(), "Can not initialize grid with infinite stop value");

        //TODO: not actually sure what usize can be, need to check this


        assert!(stop > start, "Grid invalid, stop must be larger than start");
        assert!(steps >0, "Grid invalid, must have nonzero steps");
        Grid {
            start,
            stop,
            steps,
            points: steps + 1,
            step_size: (stop-start)/steps as f64,
        }
    }





}

//Base function: linear 1d interpolation between linearly spaced Grid points.
pub fn interpolation_coefficients_1d(
    grid:&Grid,
    point:&f64) -> (usize,usize,f64) {
    /*
    For an evenly spaced Grid and an arbitrary point, find the
    data needed to preform an interpolation from data on the Grid to the given point.
    We return this data in the form (i,j,x), where if the vector of data at the given Grid points
    is 'data', then the data interpolated to the point is equal to
    data_at_point = data[i]*(1-x) + data[j]*(x)
     */

    //if 'point' is smaller than the minimum point
    //present in the original Grid, we preform a constant extension
    //by returning (0,0,1), the interpolated data becomes
    //data[0]*(1-1) + data[0]*(1) = data[0]
    if point <= &grid.start {
        return (0, 0, 1.)
    }
    //if the point is greater than the maximum value in the original Grid
    //we likewise extend it. By returning (num,num,1)
    //the interpolated data becomes
    //data[num]*(1-1) + data[num]*1 = data[num]
    if point >= &grid.stop {
        (grid.steps, grid.steps, 1.)
    }
    //for points which lie between the Grid stop and start
    //we interpolate between the nearest two data points.
    else {
        //find the distance from the point to
        //the minimum Grid value
        let delta = point - grid.start;
        //the point lies between two points in the Grid
        let lower_index = (delta/grid.step_size).floor() as usize;
        let upper_index = (delta/grid.step_size).ceil() as usize;
        //to calculate the interpolated value, we need to know where
        //the point sits between the two Grid points
        let distance_to_lower_point = delta - lower_index as f64*grid.step_size;
        let fractional_distance = distance_to_lower_point/grid.step_size;
        (lower_index, upper_index, fractional_distance)
    }
}

/*
This function takes in a vector of data sampled over one regular Grid
and preforms constant extension and linear interpolation to resample the data
to a new Grid
 */
pub fn resample_1d_data(
    old_grid:&Grid,
    new_grid:&Grid,
    data:Vec<Data>) ->Vec<Data>{



    (0..new_grid.points).map(|step|{
        let step = step as f64;
        //Find the point that we want to resample the data to
        let point = new_grid.start + step*new_grid.step_size;
        let (lower,upper,fractional) = interpolation_coefficients_1d(old_grid, &point);

        return data[lower]*(1.0-fractional) +
            data[upper]*(fractional)
    }).collect()
}

/*
Helper function for dealing with 2d grids, where indexing
Grid[y][x] is flattened to Grid[y*(num y points) + x]

By storing 2d data as a single list with more complex indexing,
as opposed to a list of lists in "matrix format", we improve runtime
slightly for some tasks (~5-10%) as a single list is stored in one location
in memory, but lists in a list of lists may be scattered around in memory.
 */

pub fn index_2d(x:usize,y:usize,x_num:usize) ->usize{
    y*x_num + x
}

pub fn xy_2d(index:usize,x_num:usize) ->[usize;2]{
    let y = (index as f64/x_num as f64).floor() as usize;
    let x = index-x_num*y;
    [x,y]
}

/*
We extend on the find_interpolation_coefficients_1d function
to get coefficients for a 2-dimensional Grid.
 */
pub fn find_interpolation_coefficients_2d(
        x_grid:&Grid,
        y_grid:&Grid,
        point:&[f64;2]) ->Vec<(usize,usize,f64)>{

    let [x_location,y_location] = point;
    let (x_lower,x_upper,x_fractional) = interpolation_coefficients_1d(x_grid, x_location);
    let (y_lower,y_upper,y_fractional) = interpolation_coefficients_1d(y_grid,y_location);
    //right now the lower and upper indices are in terms of one dimensional grids
    //considered separately in the x and y direction
    //we instead return indices with respect to a 2d Grid of data


    //we use the helper function to convert between x and y indices to
    vec![(x_lower, y_lower, (1.0-x_fractional)*(1.0-y_fractional)),
         (x_lower, y_upper, (1.0-x_fractional)*(y_fractional)),
         (x_upper, y_lower, (x_fractional)*(1.0-y_fractional)),
         (x_upper, y_upper, (x_fractional)*(y_fractional))]

    /*

    //flattened 2d indices.
    let corner_1 = index_2d(x_lower, y_lower, x_grid.points);
    let corner_2 = index_2d(x_lower, y_upper, x_grid.points);
    let corner_3 = index_2d(x_upper, y_lower, x_grid.points);
    let corner_4 = index_2d(x_upper, y_upper, x_grid.points);

    (corner_1,
    corner_2,
    corner_3,
    corner_4,
    x_fractional,
    y_fractional)

     */

}

pub fn fit_2d_grid(
    x_grid:&Grid,
    y_grid:&Grid,
    positions:Vec<[f64;2]>,
    tol:f64,
)->Vec<[usize;2]>{
    /*
    Fit each position in positions to an index of the 2d grid,
    panic if this does not work within the given tolerance
     */

    let indices = positions.iter().map(|[x,y]|{
        let x_index = (x-x_grid.start)/x_grid.step_size;
        let y_index = (y-y_grid.start)/y_grid.step_size;

        assert!((x_index-x_index.round()).abs() < tol,
                "Could not fit {:?} to grid within tolerance {:?}",
                [x,y], tol);
        assert!((y_index-y_index.round()).abs() < tol,
                "Could not fit {:?} to grid within tolerance {:?}",
                [x,y], tol);
        [x_index.round() as usize,y_index.round() as usize]

    }).collect::<Vec<[usize;2]>>();

    //check that each index is accounted for
    for x in (0..x_grid.points){
        for y in (0..y_grid.points){
            assert!(indices.contains(&[x,y]), "Positions missing value at index {:?}",[x,y]);

        }
    }
    //check that there are no extras
    assert_eq!(indices.len(), y_grid.points*x_grid.points,
               "Expected {:?} positions to make grid, found {:?}",
               y_grid.points*x_grid.points, indices.len());
    indices

}
/*
pub fn resample_2d_data(
    old_x_grid:&Grid,
    new_x_grid:&Grid,
    old_y_grid:&Grid,
    new_y_grid:&Grid,
    data:Vec<Data>,
) -> Vec<Data>{
    assert_eq!(data.len(),old_y_grid.points*old_x_grid.points);
    /*
    Analogous function to resample_1d_data, this function does the exact same thing but
    for both a regular x and regular y grid.
     */
    (0..new_x_grid.points*new_y_grid.points).map(|point|{
        let [x,y] = xy_2d(point,new_x_grid.points);
        let x_location = new_x_grid.start + x as f64*new_x_grid.step_size;
        let y_location = new_y_grid.start + y as f64*new_y_grid.step_size;

        //Find the point that we want to resample the data to
        let (corner_1,
            corner_2,
            corner_3,
            corner_4,
            x_frac,
            y_frac) = find_interpolation_coefficients_2d(
            old_x_grid,
            old_y_grid,
            &[x_location,y_location]);

        let data_1 = data[corner_1];
        let data_2 = data[corner_2];
        let data_3 = data[corner_3];
        let data_4 = data[corner_4];

        return
            data_1*(1.- x_frac)*(1.-y_frac)
            + data_2*(1.- x_frac)*(y_frac)
            + data_3*( x_frac)*(1.-y_frac)
            + data_4*(x_frac)*(y_frac)

    }).collect()
}

 */




/*
pub fn interpolate_2d_grid_of_2d_data(data:&Vec<Vec<f64>>, x_grid:&Grid,y_grid:&Grid, points:&Vec<[f64;2]>)->Vec<Vec<f64>>{
    points.iter().map(|point|{
        let (p1,p2,p3,p4,x,y) = find_interpolation_coefficients_2d(&x_grid,&y_grid,point);
        //TODO: can probably make this faster
        data[p1].iter().zip(
            data[p2].iter().zip(
                data[p3].iter().zip(
                    data[p4].clone())))
            .map(|(p1,(p2,(p3,p4)))|{
                p1*(1.- x)*(1.-y)
                    + p2*(1.- x)*(y)
                    + p3*(x)*(1.-y)
                    + p4*(x)*(y)
            }).collect::<Vec<f64>>()
    }).collect()
}

 */



pub fn bin_up_1d(
    grid:Grid,
    super_grid_step:f64,
    offset:f64,

)->Vec<i32>{
    assert!(super_grid_step> grid.step_size,
            "Expected super grid step size to be greater than sub grid step size");
    /*

     */
    //define delta as the distance from the minimum value in the subpixel grid to the
    //center of the super pixel grid
    let half_grid_width = (grid.stop-grid.start)/2.;
    //offset is the distance from the center of the subpixel grid to the super pixel center
    let delta = half_grid_width - offset;
    (0..grid.points).map(|i|{
        let relative_distance = i as f64*grid.step_size-delta;
        (((relative_distance).abs()/super_grid_step + 1./2.).floor()*relative_distance.signum()) as i32
    }).collect::<Vec<i32>>()
}

pub fn bin_up(
    num:usize,
    scale:f64,
    offset:f64,
)->Vec<i32>{
    assert!(scale > 1.,"Scale must be greater than 1");
    let half_width = (num-1)as f64/2.;
    let delta = half_width-offset*scale;
    (0..num).map(|i|{
        let relative_distance = i as f64-delta;
        (((relative_distance).abs()/scale + 1./2.).floor()*relative_distance.signum()) as i32
    }).collect::<Vec<i32>>()
}

pub fn bin_up_square(
    num:usize,
    scale:f64,
    x_offset:f64,
    y_offset:f64,
){
    let mut result_size = (num as f64/scale).ceil() as usize;
    if result_size%2 ==1{
        result_size += 1;
    }
    //result size is an odd sized matrix



    let x_bins = bin_up(num,scale,x_offset);
    let y_bins = bin_up(num,scale,y_offset);
    let x_max = x_bins.iter().max_by(|a,b|a.abs().cmp(&b.abs()));
    let y_max = x_bins.iter().max_by(|a,b|a.abs().cmp(&b.abs()));


}

pub fn bin_up_to_square_patch(
    data:&Vec<Vec<f64>>,
    x_offset:f64,
    y_offset:f64,
    scale:f64,
    output_size:usize) -> Vec<Vec<f64>>{
    assert_eq!(output_size%2,1, "output size should be odd");

    let super_pixel_offset = (output_size as f64/2.0).floor() as i32;

    let x_num = data[0].len();
    let y_num = data.len();
    let x_bins = bin_up(x_num,scale,x_offset);
    let y_bins = bin_up(y_num,scale,y_offset);

    let mut binned = (0..output_size).map(|_|{
        (0..output_size).map(|_|{
            0.0
        }).collect::<Vec<f64>>()
    }).collect::<Vec<Vec<f64>>>();
    (0..y_num).for_each(|y|{
        (0..x_num).for_each(|x|{
            let x_bin = (x_bins[x] + super_pixel_offset) ;
            let y_bin = (y_bins[y] + super_pixel_offset);
           //println!("{x_bin}");

            binned[y_bin as usize][x_bin as usize] += data[y][x];
        });
    });
    binned


}


#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn test_indices(){
        assert_eq!([1,1], xy_2d(6,5));
        assert_eq!(index_2d(3,1,7),10);
    }

    #[test]
    fn bin_up_1d_test(){
        let grid = Grid::new(-6.,0.,6);

        let vec = bin_up_1d(grid,3.0,0.0);
        let result = vec![-1, -1, 0, 0, 0, 1, 1];
        vec.iter().zip(result).for_each(|(a,b)|{
            assert_eq!(*a,b)
        });


        let grid = Grid::new(0.,5.,5);

        let vec = bin_up_1d(grid,2.0,0.0);
        let result = vec![-1, -1, 0, 0, 1, 1];
        vec.iter().zip(result).for_each(|(a,b)|{
            assert_eq!(*a,b)
        });

    }
}
