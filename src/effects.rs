use rand::rngs::SmallRng;
use rand::SeedableRng;
use rand_distr::{Distribution, Normal, Poisson};
use crate::deep_config::*;
use crate::spectra::*;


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
                    *element = element.floor()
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



#[cfg(test)]
mod tests{

    const SIZE: usize = 100; // >9 for random element check tests
    const E: f64 = 0.0000001;

    use rand::distr::Distribution;
    use rand::prelude::SmallRng;
    use rand::SeedableRng;
    use rand_distr::Normal;
    use crate::effects::Effects::*;
    /* need tests still: 
        Poisson,
        ReadNoise(Data),
        PositionalDarkCurrent(Vec<Data>),
        PositionalReadNoise(Vec<Data>),
        PositionalVinietting(Vec<Data>)
         */

    #[test]
    fn dark_current(){
        let mut rng = rand::rng();
        let normal = rand_distr::Normal::new(100.,20.).unwrap();
        let mut detector = (0..SIZE).map(|i|
            {
             normal.sample(&mut rng)
            }).collect::<Vec<f64>>();
        let sum1 = detector.iter().sum::<f64>();
        let e1 = detector[9];
        let dark_current = DarkCurrent(4.0);
        dark_current.apply(&mut detector);
        let e2 = detector[9];
        let sum2 = detector.iter().sum::<f64>();
        assert!((sum2-sum1-4.0*SIZE as f64)< E);
        assert!((e2-e1-4.0)< E);

    }
    #[test]
    fn exposure_time(){
        let mut rng = rand::rng();
        let normal = rand_distr::Normal::new(100.,20.).unwrap();
        let mut detector = (0..SIZE).map(|i|
            {
                normal.sample(&mut rng)
            }).collect::<Vec<f64>>();
        let sum1 = detector.iter().sum::<f64>();
        let e1 = detector[9];
        let dark_current = ExposureTime(10.);
        dark_current.apply(&mut detector);
        let e2 = detector[9];
        let sum2 = detector.iter().sum::<f64>();
        assert!((sum2/10. - sum1)< E);
        assert!((e2/10.-e1)< E);
    }
    #[test]
    fn vinietting(){
        let mut rng = rand::rng();
        let normal = rand_distr::Normal::new(100.,20.).unwrap();
        let mut detector = (0..SIZE).map(|i|
            {
                normal.sample(&mut rng)
            }).collect::<Vec<f64>>();
        let sum1 = detector.iter().sum::<f64>();
        let e1 = detector[9];
        let vinietting = Vinietting(0.75);
        vinietting.apply(&mut detector);
        let e2 = detector[9];
        let sum2 = detector.iter().sum::<f64>();
        assert!((sum2/0.75 - sum1)< E);
        assert!((e2/0.75-e1)< E);
    }
    #[test]
    fn gain(){
        let mut rng = rand::rng();
        let normal = rand_distr::Normal::new(100.,20.).unwrap();
        let mut detector = (0..SIZE).map(|i|
            {
                normal.sample(&mut rng)
            }).collect::<Vec<f64>>();
        let sum1 = detector.iter().sum::<f64>();
        let e1 = detector[9];
        let gain = Gain(10.);
        gain.apply(&mut detector);
        let e2 = detector[9];
        let sum2 = detector.iter().sum::<f64>();
        assert!((sum2*10. - sum1)< E);
        assert!((e2*10.-e1)< E);
    }
    #[test]
    fn saturation(){
        let mut rng = rand::rng();
        let normal = rand_distr::Normal::new(100.,20.).unwrap();
        let mut detector = (0..SIZE).map(|i|
            {
                normal.sample(&mut rng)
            }).collect::<Vec<f64>>();
        let mut after = detector.clone();

        let saturation = Saturation(100.);
        saturation.apply(&mut after);
        for i in (0..SIZE){
            if detector[i] < 100.{
                assert!(detector[i] == after[i])
            }else{
                assert!(after[i]==100.)
            }

        }
    }
    #[test]
    fn floor(){
        let mut rng = rand::rng();
        let normal = rand_distr::Normal::new(100.,20.).unwrap();
        let mut detector = (0..SIZE).map(|i|
            {
                normal.sample(&mut rng)
            }).collect::<Vec<f64>>();
        let mut after = detector.clone();

        Floor.apply(&mut after);
        for i in (0..SIZE){
            assert!(detector[i].floor()== after[i])
        }
    }

}








