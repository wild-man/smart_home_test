use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
};

use crate::transport::{DeviceIdType, DeviceMessage};

use super::MsgTransport;
use std::cell::RefCell;

pub type DeviceIdZero = u32;

#[derive(Debug)]
pub struct Transport {
    senders: RefCell<Vec<Sender<DeviceMessage>>>,
}

pub struct MscpTransportListeners {}

impl MsgTransport for Transport {
    type TransportListeners = MscpTransportListeners;

    fn generate_device_id(&mut self) -> DeviceIdType {
        0
    }

    fn get_device_commands_listeners(&self, _device_id: &DeviceIdType) -> Self::TransportListeners {
        MscpTransportListeners {}
    }

    fn start_device_msg_listener_thread(
        &self,
        _listeners: Self::TransportListeners,
    ) -> Option<(
        JoinHandle<()>,
        Option<Receiver<DeviceMessage>>,
        Option<Sender<DeviceMessage>>,
    )> {
        let (to_device_sender, device_recv) = mpsc::channel::<DeviceMessage>();

        let thread = thread::spawn(move || {
            while let Ok(msg) = device_recv.recv() {
                println!("Received message: {:?}", msg);
            }
        });
        let mut senders = self.senders.borrow_mut();
        senders.push(to_device_sender);

        Some((thread, None, None))
    }

    fn get_device_senders(&self) -> Vec<Sender<DeviceMessage>> {
        self.senders.borrow().clone()
    }
}

impl Transport {
    pub fn new() -> Self {
        Self {
            senders: RefCell::new(Vec::new()),
        }
    }
}
