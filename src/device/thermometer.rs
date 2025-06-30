use rand::Rng;

// SmartThermometer
pub struct SmartThermometer {
    temperature: f64,
}

impl Default for SmartThermometer {
    fn default() -> Self {
        Self::new()
    }
}

impl SmartThermometer {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        SmartThermometer {
            temperature: rng.gen_range(15.0..30.0),
        }
    }

    pub fn get_temperature(&self) -> f64 {
        self.temperature
    }
}
