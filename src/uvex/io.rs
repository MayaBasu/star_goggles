use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use log::warn;
use uvex_fitrs::{Fits, FitsData, FitsDataArray, HeaderValue};
use crate::engine::data_processing::{bin_up_to_square_patch, fit_2d_grid, Grid};
use crate::engine::engine_config::{Data, WAVE_TOL};
use crate::uvex::uvex_config::{DETECTOR_PIXELS, TOL};
/*
Functions which load different types of files
 */
pub enum Load {
    ScopesimSpectralResponse,
    DetectorPlaneEffect,
}

/*
General control for how much output text should be printed from loading/running functions
 */

pub enum Verbosity{
    AbsolutelyEverything,
    LightChatter,
    Silent,
}

impl Verbosity{
    pub fn differ(&self, all:&str,some:&str){
        match self{
            Verbosity::AbsolutelyEverything => {
                if all.len() != 0{
                    println!("{}", all)}}
            Verbosity::LightChatter => {
                if some.len() != 0{
                    println!("{}", some)
                }}
            Verbosity::Silent => {}
        }
    }
    pub fn both(&self, both:&str){
        match self{
            Verbosity::AbsolutelyEverything => {
                if both.len() != 0{
                    println!("{}", both)}}
            Verbosity::LightChatter => {
                if both.len() != 0{
                    println!("{}", both)
                }}
            Verbosity::Silent => {}
        }
    }
}
/*
Loader for scopesim style spectral files
 */

pub fn spectral_loader_uvex_format(path:&str, verbosity:Verbosity) {
    /*
    Behavior:
    1. Skip blank lines
    2. For each line starting with #, expect key: value
    3. First non blank, non comment line is parsed as the header
    4. All comments are ignored, except for wavelength_unit, which is used to
    convert data to nm.
    5. Data column is expected to be in a fractional state.
    6. Returns each data column as a spectral response
    7. modify config values below to change expected
     */

    //comment key which specifies the wavelength unit
    let wavelength_unit_key = "wavelength_unit";
    let wavelength_header = "wavelength";
    let mut wave_units = "";
    let mut found_header = false;
    let mut num_columns = 0;
    let mut num_data_lines = 0;
    let mut num_comments = 0;
    let mut comments = HashMap::new();
    let mut blank_lines = 0;
    let mut wavelength_column = 0;
    let mut columns:Vec<Vec<f64>> = Vec::new();

    let time = std::time::Instant::now();
    verbosity.both(&format!("\x1b[93m Reading file {path} in ScopeSimResponse format... \x1b[0m"));
    let file = File::open(path)
        .expect(&format!("Failed to open {path} when attempting to load spectral response."));
    let reader = BufReader::new(file);
    for (i,line) in reader.lines().enumerate(){
        let line = line
            .expect(&format!("Failed to read line {i} in file {path}"));
        //1. Check if the line is blank by deleting any whitespace and then checking if the length is 0
        let no_whitespace_line:String = line.chars()
            .filter(|c| !c.is_whitespace()).collect();
        if no_whitespace_line.len() == 0{
            verbosity.differ(&format!("  Skipped blank line at {i}"), "");
            blank_lines += 1;
            continue
        }
        //Trim whitespace before and after line
        let line = line.trim();
        //2. Check if the first character in the line is #
        if line.chars().next().unwrap() == '#'{
            //remove # from the front of the comment
            let mut chars = line.chars();
            chars.next();
            let line = chars.as_str();
            //split the comment by ':'
            let mut comment:Vec<&str> = line.split(":").collect();
            //remove whitespace from key and value components
            // check that each component was not only whitespace
            let comment:Vec<&str> = comment.iter_mut().map(|item|{
                let item = item.trim();
                assert_ne!(item.len(), 0, "Key or value in comment has length 0");
                item
            }).collect();
            //check that we get two pieces as expected
            assert_eq!(comment.len(),2,
                       "Failed to parse line {i} in file {path} \
                       -> expected format for comments is # key: value");
            verbosity.differ(
                &format!("  Comment read: key = {:?}, value = {:?}",comment[0],comment[1] ), "");

            num_comments += 1;
            comments.insert(
                comment[0].to_string(),
                comment[1].to_string(),
            );
            continue
        }
        if !found_header{
            /*
            Read headers
             */
            //split header line by whitespace
            let headers:Vec<&str> = line.split_whitespace().collect();
            verbosity.differ(
                &format!("  Headers: {:?}",headers ), ""
            );
            //count the number of headers which match wavelength_header
            let num_wavelength_headers = headers.iter().filter(|header|header.chars().eq(wavelength_header.chars())).count();
            //we expect this to be exactly 1
            assert_eq!(num_wavelength_headers, 1, "Failed to parse file because header row was expected to have exactly one instance of {:?}",wavelength_header);
            //save the column which has the wvelengths
            wavelength_column = headers.iter().position(|header|header.chars().eq(wavelength_header.chars())).unwrap();
            verbosity.differ(
                &format!("  Wavelength column is column #{:?}",wavelength_column), ""
            );
            for _ in headers{
                columns.push(Vec::new())
            }
            num_columns = columns.len();
            found_header = true;
            continue
        }
        if found_header{
            //split data line by whitespace
            let values:Vec<&str> = line.split_whitespace().collect();
            assert_eq!(values.len(), num_columns, "Line {i} had {:?} entries, expected {num_columns} entries", values.len());
            for i in 0..num_columns{
                columns[i].push(values[i].parse::<Data>()
                    .expect(&format!("Could not parse {:?} as Data type \n\
                    Data type is probably f64 or f32, see deep_config file",values[i])))
            }
            num_data_lines += 1;
            continue
        }
        panic!("Could not find header in file ")
    }
    assert!(columns[0].len()>1,"One or less data points parsed");
    match comments.get(wavelength_unit_key){
        Some(unit)=>{wave_units = unit},
        None =>{warn!("UNITS NOT SPECIFIED -> using angstroms as default value \n\
        expected '#{:?}: unit' in header",wavelength_unit_key);
        wave_units = "angstroms"}
    }
    let mut wave_min = columns[wavelength_column][0];
    let mut wave_max = columns[wavelength_column][num_data_lines-1];
    assert!(wave_max>wave_min,"Expected wavelengths in acending order");


    verbosity.differ(&format!("   Parsed file in {:?}ms \n      \
    comments = {num_comments}\n      \
    blank lines = {blank_lines}\n      \
    columns = {num_columns}\n      \
    data entries = {num_data_lines}\n      \
    wave min = {:?}\n      \
    wave max = {:?}\n      \
    wave unit = {wave_units}", time.elapsed().as_millis(),
                              wave_min,
                              wave_max,
                                ),""

    );

    let conversion_factor = match wave_units{
        "A" => {1.}
        //TODO: add in \circ{A}? and maybe other units
        "angstroms" => {1.}
        "nm" => {
            verbosity.both("Converting wavelengths from nm to angstorms");
            10.}
        "um" => {
            verbosity.both("Converting wavelengths from um to angstorms");
            10000.}
        &_ => {panic!("Failed to parse unknown unit {:?}",wave_units)}
    };

    //convert wavelengths to angstroms with the determined conversion factor
    for val in columns[wavelength_column].iter_mut(){
        *val *= conversion_factor
    }
    //update wave min and wave max now that the values have been converted to angstroms
    let wave_min = columns[wavelength_column][0];
    let wave_max = columns[wavelength_column][num_data_lines-1];

    /*
    Check that the wavelengths are evenly spaced, within the numerical tolorance
    WAVE_TOL which is in angstroms
     */

    let average_step = (wave_max-wave_min)/(num_data_lines-1) as f64;
    for i in 0.. num_data_lines-1{
        assert!((columns[wavelength_column][i]
            -columns[wavelength_column][i+1]
            +average_step).abs() < WAVE_TOL,
                "Wavelengths {i}-{:?} are not evenly spaced to WAVE_TOL precision",
                i+1)
    }
   // println!("{:?}", columns[wavelength_column]);

}


pub fn detector_effect_loader(path:&str) ->Vec<Vec<Data>> {
    let fits = Fits::open(path).expect(&format!("Failed to open {path} as FITS file"));

    let effects = fits.iter().map(|hdu|{
        let (data,shape) = match hdu.read_data() {
            FitsData::FloatingPoint64(FitsDataArray { shape, data }) => (data,shape),
            FitsData::FloatingPoint32(FitsDataArray { shape, data }) => {
                let data = data.into_iter().map(|x|x as Data).collect();
                (data,shape)},
            _ => {panic!("Failed to read data from FITS file: {path}")}
        };
        assert_eq!(shape[0], DETECTOR_PIXELS,
                   "tried to load detector effect, expected shape x = {:?}, found {:?}",DETECTOR_PIXELS,shape[0]);
        assert_eq!(shape[1], DETECTOR_PIXELS,
                   "tried to load detector effect, expected shape y = {:?}, found {:?}",DETECTOR_PIXELS,shape[1]);
        data

    }).collect::<Vec<Vec<f64>>>();

    effects

}


pub fn detector_layout_loader(path:&str) {

}

/*
pub fn psf_directory_loader(path:&str,verbosity: Verbosity) -> PsfGrid {
    /*
    Keys to FITS header values which indicate position of psf on sky
     */
    let now = std::time::Instant::now();
    let x_key = "XFLD";
    let y_key = "YFLD";

    verbosity.both(&format!("Loading PSF files from {:?}", path));
    let paths = std::fs::read_dir(path).expect(&format!("Failed to read psf directory path at {:?}",path));
    let mut psfs = Vec::new();
    
    for path in paths {

        let path = path.unwrap().path();
        if !path.clone().into_os_string().into_string().unwrap().contains("fits"){
            verbosity.differ(&format!("Skipping file {:?} because lack of .fits extension", path),"");
            continue
        }
        
        let fits = Fits::open(&path).expect(&format!("Failed to open FITS file: {:?}",&path));
        let primary_hdu= fits.iter().next().expect("Couldn't find primary HDU");
        let (mut data,shape) = match primary_hdu.read_data() {
            FitsData::FloatingPoint32(FitsDataArray { shape, data }) =>
                (data.iter().map(|x| *x as Data).collect::<Vec<Data>>(),shape),
            FitsData::FloatingPoint64(FitsDataArray { shape, data }) =>
                (data.iter().map(|x| *x as Data).collect::<Vec<Data>>(),shape),
            _ => panic!("Could not unpack PSF data")
        };

        let normalization:f64 = data.iter().sum();
        let data:Vec<f64> = data.iter().map(|x|x/normalization).collect();
        assert_eq!(data.len(), shape[0]*shape[1],"FITS data and shape are incompatible");
        
        
        let x_pos = match primary_hdu.value(&x_key).expect("failed to get x position key") {
            HeaderValue::CharacterString(string) => { 
                string.parse().expect(&format!("failed to parse x position for psf: {:?}",path))}
            HeaderValue::RealFloatingNumber(i) => {*i}
            _ => {panic!("failed to parse x position header value {:?}", path)}
        };

        let y_pos = match primary_hdu.value(&y_key).expect("failed to get y position key") {
            HeaderValue::CharacterString(string) => { 
                string.parse().expect(&format!("failed to parse y position for psf: {:?}",path))}
            HeaderValue::RealFloatingNumber(i) => {*i}
            _ => {panic!("failed to parse y position header value {:?}", path)}
        };



        let x_pos_det = match primary_hdu.value("XPOS").expect("failed to get x position key") {
            HeaderValue::CharacterString(string) => {
                string.parse().expect(&format!("failed to parse x position for psf: {:?}",path))}
            HeaderValue::RealFloatingNumber(i) => {*i}
            _ => {panic!("failed to parse x position header value {:?}", path)}
        };

        let y_pos_det = match primary_hdu.value("YPOS").expect("failed to get y position key") {
            HeaderValue::CharacterString(string) => {
                string.parse().expect(&format!("failed to parse y position for psf: {:?}",path))}
            HeaderValue::RealFloatingNumber(i) => {*i}
            _ => {panic!("failed to parse y position header value {:?}", path)}
        };


        psfs.push(([x_pos,y_pos],shape,(data,[x_pos,y_pos])))
    }
    
    println!("Loaded {:?} PSF files from {:?} in {:?} ms", psfs.len(),path,now.elapsed().as_millis());
    
    /*
    Try to figure out the grid that the psf files are on
     */

    //sort list of PSFs by x position
    psfs.sort_by(|psf1,psf2|{
        f64::total_cmp(&psf1.0[0], &psf2.0[0])
    });
    let min_x =psfs[0].0[0];
    let max_x = psfs[psfs.len()-1].0[0];

    //isolate the first row

    let x_num = psfs.iter().filter(|psf| {
        (psf.0[0] - min_x).abs() < TOL
    }).collect::<Vec<&([f64;2],Vec<usize>,(Vec<f64>,[f64;2]))>>().len();

    let x_grid = Grid::new(min_x,max_x,x_num-1);


    //possibly more efficient with two "fold" calls, but
    // this is not an area that needs optimization

    //sort list of PSFs by y position
    psfs.sort_by(|psf1,psf2|{
        f64::total_cmp(&psf1.0[1], &psf2.0[1])
    });
    let min_y = psfs[0].0[1];
    let max_y = psfs[psfs.len()-1].0[1];

    let y_num = psfs.iter().filter(|psf| {
        (psf.0[1] - min_y).abs() < TOL
    }).collect::<Vec<&([f64;2],Vec<usize>,(Vec<f64>,[f64;2]))>>().len();

    let y_grid = Grid::new(min_y,max_y,y_num-1);

    verbosity.differ(&format!("Auto Detection of x grid: {:?} \n Auto Detection of y grid: {:?}",x_grid,y_grid),"");

    let positions = psfs.iter().map(|psf|psf.0).collect::<Vec<[f64;2]>>();

    //attempt to fit positions to grid
    let indices = fit_2d_grid(&x_grid,&y_grid,positions,TOL);
    //little hashy
    let mut indexed_pfs = HashMap::new();
    indices.iter().zip(psfs).for_each(|(index,psf)|{
        let data = psf.2.0.chunks_exact(psf.1[0]).map(|c|c.to_vec()).collect::<Vec<Vec<f64>>>();
        indexed_pfs.insert(*index, (data,psf.2.1));
    });
    PsfGrid{
        grid_x:x_grid,
        grid_y:y_grid,
        data:indexed_pfs}

}

 */



pub fn psf_directory_loader2(path:&str,oversampling:usize,verbosity: Verbosity) -> PsfGrid {
    /*
    Keys to FITS header values which indicate position of psf on sky
     */
    let now = std::time::Instant::now();
    let x_key = "XFLD";
    let y_key = "YFLD";

    verbosity.both(&format!("Loading PSF files from {:?}", path));
    let paths = std::fs::read_dir(path).expect(&format!("Failed to read psf directory path at {:?}",path));
    let mut psfs = Vec::new();

    for path in paths {

        let path = path.unwrap().path();
        if !path.clone().into_os_string().into_string().unwrap().contains("fits"){
            verbosity.differ(&format!("Skipping file {:?} because lack of .fits extension", path),"");
            continue
        }

        let fits = Fits::open(&path).expect(&format!("Failed to open FITS file: {:?}",&path));
        let primary_hdu= fits.iter().next().expect("Couldn't find primary HDU");
        let (mut data,shape) = match primary_hdu.read_data() {
            FitsData::FloatingPoint32(FitsDataArray { shape, data }) =>
                (data.iter().map(|x| *x as Data).collect::<Vec<Data>>(),shape),
            FitsData::FloatingPoint64(FitsDataArray { shape, data }) =>
                (data.iter().map(|x| *x as Data).collect::<Vec<Data>>(),shape),
            _ => panic!("Could not unpack PSF data")
        };

        let normalization:f64 = data.iter().sum();
        let data:Vec<f64> = data.iter().map(|x|x/normalization).collect();
        assert_eq!(data.len(), shape[0]*shape[1],"FITS data and shape are incompatible");


        let x_pos = match primary_hdu.value(&x_key).expect("failed to get x position key") {
            HeaderValue::CharacterString(string) => {
                string.parse().expect(&format!("failed to parse x position for psf: {:?}",path))}
            HeaderValue::RealFloatingNumber(i) => {*i}
            _ => {panic!("failed to parse x position header value {:?}", path)}
        };

        let y_pos = match primary_hdu.value(&y_key).expect("failed to get y position key") {
            HeaderValue::CharacterString(string) => {
                string.parse().expect(&format!("failed to parse y position for psf: {:?}",path))}
            HeaderValue::RealFloatingNumber(i) => {*i}
            _ => {panic!("failed to parse y position header value {:?}", path)}
        };



        let x_pos_det = match primary_hdu.value("XPOS").expect("failed to get x position key") {
            HeaderValue::CharacterString(string) => {
                string.parse().expect(&format!("failed to parse x position for psf: {:?}",path))}
            HeaderValue::RealFloatingNumber(i) => {*i}
            _ => {panic!("failed to parse x position header value {:?}", path)}
        };

        let y_pos_det = match primary_hdu.value("YPOS").expect("failed to get y position key") {
            HeaderValue::CharacterString(string) => {
                string.parse().expect(&format!("failed to parse y position for psf: {:?}",path))}
            HeaderValue::RealFloatingNumber(i) => {*i}
            _ => {panic!("failed to parse y position header value {:?}", path)}
        };


        psfs.push(([x_pos,y_pos],shape,(data,[x_pos,y_pos])))
    }

    println!("Loaded {:?} PSF files from {:?} in {:?} ms", psfs.len(),path,now.elapsed().as_millis());

    /*
    Try to figure out the grid that the psf files are on
     */

    //sort list of PSFs by x position
    psfs.sort_by(|psf1,psf2|{
        f64::total_cmp(&psf1.0[0], &psf2.0[0])
    });
    let min_x =psfs[0].0[0];
    let max_x = psfs[psfs.len()-1].0[0];

    //isolate the first row

    let x_num = psfs.iter().filter(|psf| {
        (psf.0[0] - min_x).abs() < TOL
    }).collect::<Vec<&([f64;2],Vec<usize>,(Vec<f64>,[f64;2]))>>().len();

    let x_grid = Grid::new(min_x,max_x,x_num-1);


    //possibly more efficient with two "fold" calls, but
    // this is not an area that needs optimization

    //sort list of PSFs by y position
    psfs.sort_by(|psf1,psf2|{
        f64::total_cmp(&psf1.0[1], &psf2.0[1])
    });
    let min_y = psfs[0].0[1];
    let max_y = psfs[psfs.len()-1].0[1];

    let y_num = psfs.iter().filter(|psf| {
        (psf.0[1] - min_y).abs() < TOL
    }).collect::<Vec<&([f64;2],Vec<usize>,(Vec<f64>,[f64;2]))>>().len();

    let y_grid = Grid::new(min_y,max_y,y_num-1);

    verbosity.differ(&format!("Auto Detection of x grid: {:?} \n Auto Detection of y grid: {:?}",x_grid,y_grid),"");

    let positions = psfs.iter().map(|psf|psf.0).collect::<Vec<[f64;2]>>();

    //attempt to fit positions to grid
    let indices = fit_2d_grid(&x_grid,&y_grid,positions,TOL);
    //little hashy
    let mut indexed_pfs = HashMap::new();
    indices.iter().zip(psfs).for_each(|(index,psf)|{
        let data = psf.2.0.chunks_exact(psf.1[0]).map(|c|c.to_vec()).collect::<Vec<Vec<f64>>>();

        let mut hashy = HashMap::new();


        assert!(oversampling%2 ==0, "unimplemented");
        for i in (-(oversampling as i32/2)..oversampling as i32/2){
            for j in (-(oversampling as i32/2)..oversampling as i32/2){
                let mut guess = (data[0].len() as f64/oversampling as f64).ceil() as usize  +1 ;
                if guess%2 == 0{
                    guess +=1
                }

                let output = bin_up_to_square_patch(&data, i as f64/oversampling as f64, j as f64/oversampling as f64, oversampling as f64, guess);
                hashy.insert([i,j],output);
            }
        }

        indexed_pfs.insert(*index, hashy);
    });
    PsfGrid{
        grid_x:x_grid,
        grid_y:y_grid,
        data:indexed_pfs}

}

pub struct PsfGrid{
    pub grid_x: Grid,
    pub grid_y: Grid,
    pub data: HashMap<[usize;2],(HashMap<[i32;2],Vec<Vec<f64>>>)>
}

impl PsfGrid{
    pub fn get(&self, x:usize,y:usize, i:i32, j:i32) -> &Vec<Vec<f64>>{
        self.data.get(&[x,y]).unwrap()
            .get(&[i,j]).unwrap()
    }
    pub fn interpolate(&self, x:f64,y:f64) ->Vec<>{

    }
}






pub fn star_loader(path:&str){
}