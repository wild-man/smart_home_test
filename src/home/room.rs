use crate::device::SmartDevice;

pub struct Room {
    devices: Vec<SmartDevice>,
}

impl Room {
    pub fn new(devices: Vec<SmartDevice>) -> Self {
        Room { devices }
    }

    pub fn get_device(&self, index: usize) -> &SmartDevice {
        self.devices.get(index).expect("Device index out of bounds")
    }

    pub fn get_device_mut(&mut self, index: usize) -> &mut SmartDevice {
        self.devices
            .get_mut(index)
            .expect("Device index out of bounds")
    }

    pub fn print_room_state(&self) {
        for device in &self.devices {
            device.print_state();
        }
    }

    pub fn len(&self) -> usize {
        self.devices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.devices.is_empty()
    }
}
