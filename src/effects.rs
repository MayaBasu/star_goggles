use rand::rngs::SmallRng;
use egui::accesskit::Role::DocEndnote;
use rand::SeedableRng;
use rand_distr::{Distribution, Normal, Poisson};
use crate::RustSim::deep_config::*;
use crate::RustSim::effects::Effects::{PositionalReadNoise, PositionalVinietting, Vinietting};
use crate::RustSim::spectra::*;


/*
"Effects"
PositionalDarkCurrent means one value for each pixel,
DarkCurrent is a single value over the detector plane etc.
 */

pub enum Effects{
    DarkCurrent(Data),
    ExposureTime(Data),
    Poisson,
    ReadNoise(Data),
    Gain(Data),
    Saturation(Data),
    Vinietting(Data),
    Floor,
    PositionalDarkCurrent(Vec<Data>),
    PositionalReadNoise(Vec<Data>),
    PositionalVinietting(Vec<Data>)
}

impl Effects{
    pub fn apply(self, detector: &mut Vec<Data>)->&Vec<Data>{

        let mut rng = SmallRng::seed_from_u64(1);

        match self{
            Effects::DarkCurrent(dark_current_value) => {
                //Add a constant dark current value to each pixel
                for element in detector.iter_mut(){
                    *element += dark_current_value
                }
                detector
            }
            Effects::ExposureTime(seconds) => {
                //Multiply each detector value by the exposure time
                for element in detector.iter_mut(){
                    *element *= seconds
                }
                detector
            }
            Effects::Poisson => {
                //Replace each value in the detector by a random poisson sample
                //with lambda equal to the original value. Unless the value is 0,
                // in which case it is unchanged
                for element in detector.iter_mut(){
                    if element == &mut 0.0 {
                        continue
                    }
                    let poisson = Poisson::new(*element).unwrap();
                    *element = poisson.sample(&mut rng)
                    //TODO: Use sample_iter? Have not actually seen this improve performance
                }
                detector
            }
            Effects::ReadNoise(read_noise) => {
                //add read noise to each pixel, each value chosen from a single normal distribution
                //if the normal distribution returns a negative value, we do not use it
                //unless read_noise is 0.0, then we return the original data
                if read_noise == 0.0 {
                    return detector
                }

                let read_noise = Normal::new(0.0,read_noise).unwrap();
                for element in detector.iter_mut(){
                    let sample = read_noise.sample(&mut rng);
                    if sample < 0.0{
                        continue
                    }
                    *element += sample
                }
                detector

            }
            Effects::Gain(gain) => {
                //divide each value in the detector by the gain, checking to make sure gain != 0
                assert_ne!(gain, 0.0, "Gain initialized to 0.0, can not divide data by gain");
                for element in detector.iter_mut(){
                    *element /= gain
                }
                detector
            }
            Effects::Saturation(saturation) => {
                //cap values at the saturation threshold
                for element in detector.iter_mut(){
                    if *element >= saturation {
                        *element = saturation
                    }
                }
                detector

            }
            Effects::Vinietting(vinietting) => {
                //multiply each value in the detector by a single vinietting value
                for element in detector.iter_mut(){
                    *element *= vinietting
                }
                detector
            }
            Effects::Floor => {
                //compute the floor of each value
                for element in detector.iter_mut(){
                    *element *= element.floor()
                }
                detector
            }
            Effects::PositionalDarkCurrent(dark_current) => {
                for (i,element) in detector.iter_mut().enumerate(){
                    *element += dark_current[i]
                }
                detector
            }
            Effects::PositionalReadNoise(read_noise) => {
                for (i,element) in detector.iter_mut().enumerate(){
                    if read_noise[i] == 0.0{
                        continue
                    }
                    let read_noise = Normal::new(0.0,read_noise[i]).unwrap();
                    let read_noise = read_noise.sample(&mut rng);
                    if read_noise < 0.0{
                        continue
                    }
                    *element += read_noise;
                }
                detector
            }
            Effects::PositionalVinietting(vinietting) => {
                for (i,element) in detector.iter_mut().enumerate(){
                    *element *= vinietting[i]
                }
                detector
            }
        }
    }
}



pub fn speedtest_effects(){
    let mut rng = rand::rng();

    let mut detector = [1.0;DETECTOR_PIXELS*DETECTOR_PIXELS].to_vec();
    let mut effect = Vec::new();
    let dit = rand_distr::Uniform::new(0.0,10.0).unwrap();
    for i in 0..DETECTOR_PIXELS*DETECTOR_PIXELS{
        effect.push(dit.sample(&mut rng))
    }
    //let effect = [2.0;DETECTOR_PIXELS*DETECTOR_PIXELS].to_vec();
    let effect = PositionalVinietting(effect);

    let now = std::time::Instant::now();
    effect.apply(&mut detector);
    println!("{}  {:?}  {:?}",DETECTOR_PIXELS*DETECTOR_PIXELS,
    detector.iter().sum::<f64>(), now.elapsed().as_millis());





}







