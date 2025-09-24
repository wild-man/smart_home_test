use std::{
    sync::{
        Arc,
        mpsc::{Receiver, Sender},
    },
    thread::JoinHandle,
};

use std::sync::RwLock;
pub const START_PORT: u32 = 8000;
pub const START_DEVICE_ID: DeviceIdType = 10000;

pub const UDP_REPORTS_HOST: &str = "localhost";
pub const UDP_REPORTS_PORT: u32 = 9000;

pub type DeviceIdType = u32;

pub mod mpsc;
pub mod tcp;

#[derive(Debug, Clone)]
pub struct DeviceMessage(pub String);

pub type HomeTransport<L> = Arc<RwLock<dyn MsgTransport<TransportListeners = L>>>;

pub trait MsgTransport {
    type TransportListeners;

    fn generate_device_id(&mut self) -> DeviceIdType;
    fn get_device_commands_listeners(&self, device_id: &DeviceIdType) -> Self::TransportListeners;
    fn start_device_msg_listener_thread(
        &self,
        listeners: Self::TransportListeners,
    ) -> Option<(
        JoinHandle<()>,
        Option<Receiver<DeviceMessage>>,
        Option<Sender<DeviceMessage>>,
    )>;

    fn get_device_senders(&self) -> Vec<Sender<DeviceMessage>>;
}
