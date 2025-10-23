pub mod socket;
pub mod thermometer;

use socket::SmartSocket;
use thermometer::SmartThermometer;

#[derive(Debug, Clone)]
pub enum SmartDeviceType {
    Thermometer,
    Socket,
}

#[derive(Debug, Clone)]
pub struct SmartDeviceBuilder {
    pub device_type: SmartDeviceType,
    pub name: String,
}

impl SmartDeviceBuilder {
    pub fn socket(socket_name: impl Into<String>) -> Self {
        SmartDeviceBuilder {
            device_type: SmartDeviceType::Socket,
            name: socket_name.into(),
        }
    }

    pub fn thermometer(therm_name: impl Into<String>) -> Self {
        SmartDeviceBuilder {
            device_type: SmartDeviceType::Thermometer,
            name: therm_name.into(),
        }
    }
}

#[derive(Debug)]
pub enum SmartDevice {
    Thermometer(SmartThermometer),
    Socket(SmartSocket),
}

impl From<SmartThermometer> for SmartDevice {
    fn from(thermometer: SmartThermometer) -> Self {
        SmartDevice::Thermometer(thermometer)
    }
}

impl From<SmartSocket> for SmartDevice {
    fn from(socket: SmartSocket) -> Self {
        SmartDevice::Socket(socket)
    }
}

impl PartialEq for SmartDevice {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (SmartDevice::Thermometer(a), SmartDevice::Thermometer(b)) => a == b,
            (SmartDevice::Socket(a), SmartDevice::Socket(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for SmartDevice {}

pub trait SmartDeviceImpl {
    fn get_name(&self) -> String;
    fn get_device_id(&self) -> String;
    fn get_device_value(&self) -> String;
    fn get_state(&self) -> String;
    fn print_state(&self);
}

impl SmartDeviceImpl for SmartDevice {
    fn get_name(&self) -> String {
        match self {
            SmartDevice::Thermometer(thermometer) => thermometer.get_name().to_string(),
            SmartDevice::Socket(socket) => socket.get_name().to_string(),
        }
    }

    fn get_device_id(&self) -> String {
        match self {
            SmartDevice::Thermometer(thermometer) => thermometer.get_device_id().to_string(),
            SmartDevice::Socket(socket) => socket.get_device_id().to_string(),
        }
    }

    fn get_device_value(&self) -> String {
        match self {
            SmartDevice::Thermometer(thermometer) => thermometer.get_device_value().to_string(),
            SmartDevice::Socket(socket) => socket.get_device_value().to_string(),
        }
    }

    fn get_state(&self) -> String {
        match self {
            SmartDevice::Thermometer(thermometer) => thermometer.get_state().to_string(),
            SmartDevice::Socket(socket) => socket.get_state().to_string(),
        }
    }

    fn print_state(&self) {
        match self {
            SmartDevice::Thermometer(thermometer) => {
                println!(
                    "  Smart Thermometer {}/({}): {}°C",
                    thermometer.get_name(),
                    thermometer.get_device_id(),
                    thermometer.get_device_value()
                );
            }
            SmartDevice::Socket(socket) => {
                println!(
                    "  Smart Socket {}/({}): {} (last power consumption: {} W)",
                    socket.get_name(),
                    socket.get_device_id(),
                    socket.get_state(),
                    socket.get_device_value()
                );
            }
        }
    }
}
