use std::fmt::Display;

use smart_home_lib::{
    device::{SmartDevice, SmartDeviceImpl, socket::SmartSocket, thermometer::SmartThermometer},
    home::{Home, room::Room},
};

pub struct Reporter<'a> {
    items: Vec<Box<&'a dyn Reportertable>>,
}

impl Display for Reporter<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Reporter")
    }
}

pub trait Reportertable {
    fn report(&self);
}

impl Reportertable for Reporter<'_> {
    fn report(&self) {
        println!("{}", self);
        for r in self.items.iter() {
            r.report();
        }
    }
}

impl Reportertable for Home {
    fn report(&self) {
        println!("Home: total rooms: {}", self.total_rooms());
        for room in self.rooms.iter() {
            room.1.report();
        }
    }
}

impl Reportertable for Room {
    fn report(&self) {
        println!("Room: {} devices: {}", self.name, self.total_devices());
        for device in self.devices.iter() {
            device.1.report();
        }
    }
}

impl Reportertable for SmartDevice {
    fn report(&self) {
        println!(
            "SmartDevice: {}; current value: {}",
            self.get_name(),
            self.get_device_value()
        );
    }
}

impl Reportertable for SmartSocket {
    fn report(&self) {
        println!(
            "SmartSocket: {}; {}",
            self.get_name(),
            self.get_device_value()
        );
    }
}

impl Reportertable for SmartThermometer {
    fn report(&self) {
        println!(
            "SmartThermometer: {}; {}",
            self.get_name(),
            self.get_device_value()
        );
    }
}

impl<'a, 'b> Reporter<'a>
where
    'b: 'a,
{
    pub fn new() -> Self {
        Reporter { items: Vec::new() }
    }

    pub fn add<T: Reportertable>(mut self, device: &'b T) -> Self {
        self.items.push(Box::new(device));
        self
    }
}
