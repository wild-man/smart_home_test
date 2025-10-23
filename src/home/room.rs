use crate::device::SmartDevice;
use crate::device::SmartDeviceImpl;
use std::collections::HashMap;
use std::fmt::Display;

#[macro_export]
macro_rules! room_macro {
    ($name:expr$(,)?) => {
        Room::new($name, vec![])
    };
    ($name:expr => $($devices:expr $(,)? $(;)?)*) => {
        Room::new($name, vec![$($devices),*])
    };
}

pub struct Room {
    pub name: String,
    pub devices: HashMap<String, SmartDevice>,
}

impl Display for Room {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Room: {}", self.name)
    }
}

impl Room {
    pub fn new(name: impl Into<String>, devices: Vec<SmartDevice>) -> Self {
        let device_map = devices
            .into_iter()
            .map(|device| (device.get_name().into(), device))
            .collect();

        Room {
            name: name.into(),
            devices: device_map,
        }
    }

    pub fn total_devices(&self) -> usize {
        self.devices.len()
    }

    pub fn get_device(&self, name: impl Into<String>) -> Option<&SmartDevice> {
        self.devices.get(&name.into())
    }

    pub fn get_device_mut(&mut self, name: impl Into<String>) -> Option<&mut SmartDevice> {
        self.devices.get_mut(&name.into())
    }

    pub fn print_room_state(&self) {
        for device in &self.devices {
            device.1.print_state();
        }
    }

    pub fn len(&self) -> usize {
        self.devices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.devices.is_empty()
    }

    pub fn add_device(&mut self, device: SmartDevice) -> Result<(), String> {
        if self.devices.contains_key(&device.get_name()) {
            Err(format!(
                "Device with name '{}' already exists",
                device.get_name()
            ))
        } else {
            self.devices.insert(device.get_name().into(), device);
            Ok(())
        }
    }
}
