pub mod socket;
pub mod thermometer;

use socket::SmartSocket;
use thermometer::SmartThermometer;

// SmartDevice
pub enum SmartDevice {
    Thermometer(SmartThermometer),
    Socket(SmartSocket),
}

impl SmartDevice {
    pub fn print_state(&self) {
        match self {
            SmartDevice::Thermometer(thermometer) => {
                println!(
                    "  Smart Thermometer: {:.2}°C",
                    thermometer.get_temperature()
                );
            }
            SmartDevice::Socket(socket) => {
                println!(
                    "  Smart Socket: {} (Power: {:.2}W)",
                    if socket.get_state() { "On" } else { "Off" },
                    socket.get_power_consumption()
                );
            }
        }
    }
}
