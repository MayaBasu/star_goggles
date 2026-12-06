use super::engine_config::*;

pub struct SpectralResponse<T>{
    //Units of SpectraResponse data is "fractional"
    pub(crate) data: [T;WAVE_STEPS]
}
pub struct Spectrum<T>{
    //Units of Spectrum data is "phot-lamb"
    pub(crate) data: [T;WAVE_STEPS]
}

impl Spectrum<Data>{
    pub fn integrate(&self) -> f64{
        if USE_SIMD{
            self.simd_sum()
        }else{
            self.naive_sum()
        }
    }
    pub fn to_band(self, band:&SpectralResponse<Data>)->f64{
        (self*band).integrate()
    }
    fn simd_sum(&self) -> f64 {
        let chunks = self.data.chunks_exact(LANES);
        let remainder = chunks.remainder();

        let sum = chunks.fold([0.0f64; LANES], |mut acc, chunk| {
            let chunk: [f64; LANES] = chunk.try_into().unwrap();
            for i in 0..LANES {
                acc[i] += chunk[i];
            }
            acc
        });

        let remainder: f64 = remainder.iter().copied().sum();

        let mut reduced = 0.0f64;
        for i in 0..LANES {
            reduced += sum[i];
        }
        reduced + remainder
    }
    fn naive_sum(&self) -> f64 {
        self.data.iter().sum()
    }

}


/*
The following impl statements allow:
 1. SpectralResponse*SpectralResponse = SpectralResponse
 2. &SpectralResponse*&SpectralResponse = SpectralResponse
 3. Spectrum*SpectralResponse = Spectrum
 4. Spectrum*&SpectralResponse = Spectrum
 */

impl std::ops::Mul for SpectralResponse<Data>{
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        let multiplied = std::array::from_fn(|i|{
            self.data[i]*rhs.data[i]
        });
        SpectralResponse {
            data: multiplied
        }
    }
}
impl std::ops::Mul for &SpectralResponse<Data>{
    type Output = SpectralResponse<Data>;
    fn mul(self, rhs: Self) -> SpectralResponse<Data> {
        let multiplied = std::array::from_fn(|i|{
            self.data[i]*rhs.data[i]
        });
        SpectralResponse {
            data: multiplied
        }
    }
}
impl std::ops::Mul<SpectralResponse<Data>> for Spectrum<Data> {
    type Output = Spectrum<Data>;

    fn mul(mut self, spectral_response: SpectralResponse<Data>) -> Spectrum<Data> {

        for i in 0..WAVE_STEPS{
            self.data[i] = self.data[i]*spectral_response.data[i]
        }
        self
    }
}
impl std::ops::Mul<&SpectralResponse<Data>> for Spectrum<Data> {
    type Output = Spectrum<Data>;

    fn mul(mut self, spectral_response: &SpectralResponse<Data>) -> Spectrum<Data> {

        for i in 0..WAVE_STEPS{
            self.data[i] = self.data[i]*spectral_response.data[i]
        }
        self
    }
}



#[cfg(test)]
mod tests {
    use rand::distr::Distribution;
    use rand::prelude::SmallRng;
    use rand::SeedableRng;
    use super::*;
    use rand_distr::Normal;
    const E:f64 = 0.0000001;
    #[test]
    fn native_eq_simd(){
        let normal = Normal::new(100.,20.).unwrap();
        let mut rng = SmallRng::seed_from_u64(1);
        let mut spectrum = [0.;WAVE_STEPS];
        for s in spectrum.iter_mut(){
            *s = normal.sample(&mut rng)
        }
        let spectrum = Spectrum{data:spectrum};
        assert!((spectrum.simd_sum()-spectrum.naive_sum()).abs() < E)
    }

    #[test]
    fn check_integration(){
        let mut spectrum = [0.;WAVE_STEPS];
        for (i,s) in spectrum.iter_mut().enumerate(){
            *s = i as f64
        }
        let spectrum = Spectrum{data:spectrum};
        let expected = (WAVE_STEPS as f64/2.)*(WAVE_STEPS-1) as f64;
        assert_eq!(spectrum.integrate(), expected)
    }

    #[test]
    fn spectral_response_multiply(){
        let mut spectrum1 = [0.;WAVE_STEPS];
        for (i,s) in spectrum1.iter_mut().enumerate(){
            *s = 1./(i+1) as f64
        }
        let mut spectrum2 = [0.;WAVE_STEPS];
        for (i,s) in spectrum2.iter_mut().enumerate(){
            *s = (i+1) as f64
        }
        let spectrum1 = SpectralResponse{data:spectrum1};
        let spectrum2 = SpectralResponse{data:spectrum2};
        for result in (spectrum1*spectrum2).data{
            assert!((result-1.).abs()<E, " {:?} ",result)
        }
    }


    #[test]
    fn spectral_response_spectrum_multiply(){
        let mut spectrum1 = [0.;WAVE_STEPS];
        for (i,s) in spectrum1.iter_mut().enumerate(){
            *s = 1./(i+1) as f64
        }
        let mut spectrum2 = [0.;WAVE_STEPS];
        for (i,s) in spectrum2.iter_mut().enumerate(){
            *s = (i+1) as f64
        }
        let spectrum1 = SpectralResponse{data:spectrum1};
        let spectrum2 = Spectrum{data:spectrum2};
        for result in (spectrum2*spectrum1).data{
            assert!((result-1.).abs()<E, " {:?} ",result)
        }
    }



}