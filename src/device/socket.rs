use rand::Rng;

// SmartSocket
pub struct SmartSocket {
    is_on: bool,
    power_consumption: f64,
}

impl Default for SmartSocket {
    fn default() -> Self {
        Self::new()
    }
}

impl SmartSocket {
    pub fn new() -> Self {
        SmartSocket {
            is_on: false,
            power_consumption: 0.0,
        }
    }

    pub fn turn_on(&mut self) {
        self.is_on = true;
        let mut rng = rand::thread_rng();
        self.power_consumption = rng.gen_range(10.0..1000.0);
    }

    pub fn turn_off(&mut self) {
        self.is_on = false;
        self.power_consumption = 0.0;
    }

    pub fn get_state(&self) -> bool {
        self.is_on
    }

    pub fn get_power_consumption(&self) -> f64 {
        self.power_consumption
    }
}
