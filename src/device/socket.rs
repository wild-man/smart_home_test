use crate::transport::{UDP_REPORTS_HOST, UDP_REPORTS_PORT};
use std::{
    fmt::Display,
    sync::{
        Arc, RwLock,
        mpsc::{Receiver, Sender},
    },
    thread,
    time::Duration,
};

#[macro_export]
macro_rules! socket_macro {
    ($s:ident) => {
        $s
    };
    ($tr:ident, $name:expr $(,)? $(;)?) => {
        SmartSocket::new($tr.clone(), $name).into()
    };
}

use rand::Rng;

use crate::{
    device::SmartDeviceImpl,
    transport::{DeviceIdType, DeviceMessage, HomeTransport},
};

#[derive(Debug)]
pub struct SmartSocket {
    name: String,
    device_id: DeviceIdType,
    is_on: Arc<RwLock<bool>>,
    last_power_consumption: Arc<RwLock<f64>>,
    #[allow(dead_code)]
    emulator_handle: thread::JoinHandle<()>,
    device_msg_tcp_handler: Option<thread::JoinHandle<()>>,
    device_msg_handler: Option<thread::JoinHandle<()>>,
    device_udp_reporter_handler: Option<thread::JoinHandle<()>>,
}

impl Display for SmartSocket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Socket: {}", self.name)
    }
}

impl PartialEq for SmartSocket {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for SmartSocket {}

impl SmartSocket {
    pub fn new<L>(transport: HomeTransport<L>, name: impl Into<String>) -> Self {
        let name: String = name.into();

        let is_on = Arc::new(RwLock::new(false));
        let consumption = Arc::new(RwLock::new(0.0));

        let is_on_clone = is_on.clone();
        let consumption_clone = consumption.clone();

        let emulator_handle = thread::spawn(move || {
            let mut rng = rand::thread_rng();
            loop {
                if *is_on_clone
                    .read()
                    .expect("Failed to read is_on from emulator")
                {
                    *consumption_clone
                        .write()
                        .expect("Failed to write to power consumption from emulator") +=
                        rng.gen_range(-20.0f64..20.0);
                }

                thread::sleep(Duration::from_millis(500));
            }
        });

        let device_id = transport.write().unwrap().generate_device_id();

        let mut s = SmartSocket {
            name: name.clone(),
            device_id: device_id.clone(),
            is_on: is_on.clone(),
            last_power_consumption: consumption.clone(),
            emulator_handle,
            device_msg_tcp_handler: None,
            device_msg_handler: None,
            device_udp_reporter_handler: None,
        };

        let transport = transport.write().unwrap();
        let listeners = transport.get_device_commands_listeners(&device_id);

        if let Some((device_msg_handler, receiver, to_thread_sender)) =
            transport.start_device_msg_listener_thread(listeners)
        {
            s.device_msg_tcp_handler = Some(device_msg_handler);

            s.start_device_msg_handler(
                receiver,
                to_thread_sender,
                s.is_on.clone(),
                s.last_power_consumption.clone(),
            );
        }

        s.device_udp_reporter_handler = Some(start_udp_reporter(
            is_on.clone(),
            consumption.clone(),
            device_id.clone(),
        ));

        s
    }

    fn start_device_msg_handler(
        &mut self,
        receiver: Option<Receiver<DeviceMessage>>,
        sender: Option<Sender<DeviceMessage>>,
        is_on_arc: Arc<RwLock<bool>>,
        power_arc: Arc<RwLock<f64>>,
    ) {
        if receiver.is_none() || sender.is_none() {
            return;
        };

        let receiver = receiver.unwrap();
        let sender = sender.unwrap();
        let device_id = self.device_id.clone();

        let thread = thread::spawn(move || {
            while let Ok(msg) = receiver.recv() {
                println!("Received message: ({}) {:?}", device_id, msg);
                let out_msg = match msg.0.as_str().trim() {
                    "on" => {
                        socket_on(is_on_arc.clone(), power_arc.clone());
                        DeviceMessage("Ok".to_string())
                    }
                    "off" => {
                        socket_off(is_on_arc.clone(), power_arc.clone());
                        DeviceMessage("Ok".to_string())
                    }
                    "status" => {
                        let is_on = *is_on_arc.read().expect("Failed to read is_on");
                        let power = *power_arc.read().expect("Failed to read power");

                        let status = format!(
                            "Device {} is {}; last power consumption of {}",
                            device_id,
                            if is_on { "on" } else { "off" },
                            power
                        );
                        DeviceMessage(status)
                    }
                    _ => {
                        println!("Unknown command: {}", msg.0);
                        DeviceMessage(format!("Unknown command: {}", msg.0))
                    }
                };

                sender.send(out_msg).expect("Failed to send status");
            }
        });

        self.device_msg_handler = Some(thread);
    }

    pub fn turn_on(&self) {
        socket_on(self.is_on.clone(), self.last_power_consumption.clone());
    }

    pub fn turn_off(&self) {
        socket_off(self.is_on.clone(), self.last_power_consumption.clone());
    }

    pub fn get_state(&self) -> bool {
        *self.is_on.read().expect("Failed to read is_on")
    }

    pub fn get_device_value(&self) -> f64 {
        *self.last_power_consumption.read().unwrap()
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_device_id(&self) -> DeviceIdType {
        self.device_id
    }
}

impl SmartDeviceImpl for SmartSocket {
    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_device_id(&self) -> String {
        format!("{}", self.device_id)
    }

    fn get_device_value(&self) -> String {
        match (*self.last_power_consumption).read() {
            Ok(v) => format!("{:.20} W", *v),
            Err(_) => "Unknown".to_string(),
        }
    }

    fn get_state(&self) -> String {
        if *self.is_on.read().unwrap() {
            "On".to_string()
        } else {
            "Off".to_string()
        }
    }

    fn print_state(&self) {}
}

fn socket_on(is_on_arc: Arc<RwLock<bool>>, power_arc: Arc<RwLock<f64>>) {
    match (is_on_arc.write(), power_arc.write()) {
        (Ok(mut is_on), Ok(mut power)) if !*is_on => {
            *is_on = true;
            let mut rng = rand::thread_rng();
            *power = rng.gen_range(100.0..1000.0);
        }
        (Ok(_), Ok(_)) => eprintln!("socket already on"),
        (Err(_), _) | (_, Err(_)) => eprintln!("error locking is_on/power_consumption guards"),
    }
}

fn socket_off(is_on_arc: Arc<RwLock<bool>>, power_arc: Arc<RwLock<f64>>) {
    match (is_on_arc.write(), power_arc.write()) {
        (Ok(mut is_on), Ok(_)) if *is_on => {
            *is_on = false;
            // *power = 0.0; // save last value of power consumption
        }
        (Ok(_), Ok(_)) => eprintln!("socket already off"),
        (Err(_), _) | (_, Err(_)) => eprintln!("error locking is_on/power_consumption guards"),
    }
}

fn start_udp_reporter(
    is_on: Arc<RwLock<bool>>,
    consumption: Arc<RwLock<f64>>,
    device_id: u32,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let socket = std::net::UdpSocket::bind("0.0.0.0:0").expect("Failed to bind UDP socket");
        let target_address = format!("{}:{}", UDP_REPORTS_HOST, UDP_REPORTS_PORT);

        loop {
            thread::sleep(Duration::from_secs(5));

            let is_on = *is_on.read().expect("Failed to read is_on");
            let power = *consumption.read().expect("Failed to read power");

            let status = format!(
                "Device Id:({device_id}) status: {}; Power: {:.2} W",
                if is_on { "ON" } else { "OFF" },
                power
            );

            if let Err(e) = socket.send_to(status.as_bytes(), &target_address) {
                eprintln!("Failed to send UDP status: {}", e);
            }
        }
    })
}
