use std::{
    fmt::Display,
    ops::{Add, AddAssign},
    sync::{
        Arc, RwLock,
        mpsc::{Receiver, Sender},
    },
    thread,
    time::Duration,
};

use crate::{
    device::SmartDeviceImpl,
    transport::{DeviceIdType, DeviceMessage, HomeTransport, UDP_REPORTS_HOST, UDP_REPORTS_PORT},
};
use rand::Rng;

#[macro_export]
macro_rules! therm_macro {
    ($t:ident) => {
        $t
    };
    ($tr:ident, $name:expr $(,)? $(;)?) => {
        SmartThermometer::new($tr.clone(), $name).into()
    };
}

#[derive(Debug, Hash, Clone)]
pub struct CelsiusDegree(String);

impl std::fmt::Display for CelsiusDegree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Add<CelsiusDegree> for CelsiusDegree {
    type Output = CelsiusDegree;

    fn add(self, other: CelsiusDegree) -> Self::Output {
        CelsiusDegree(
            (self.0.parse::<f64>().unwrap() + other.0.parse::<f64>().unwrap()).to_string(),
        )
    }
}

impl Add<f64> for CelsiusDegree {
    type Output = CelsiusDegree;

    fn add(self, other: f64) -> Self::Output {
        CelsiusDegree((self.0.parse::<f64>().unwrap() + other).to_string())
    }
}

impl AddAssign<f64> for CelsiusDegree {
    fn add_assign(&mut self, rhs: f64) {
        let current = self.0.parse::<f64>().unwrap();
        self.0 = (current + rhs).to_string();
    }
}

#[allow(clippy::from_over_into)]
impl Into<f64> for CelsiusDegree {
    fn into(self) -> f64 {
        self.0.parse().unwrap()
    }
}

impl From<f64> for CelsiusDegree {
    fn from(value: f64) -> Self {
        CelsiusDegree(value.to_string())
    }
}

#[derive(Debug)]
pub struct SmartThermometer {
    name: String,
    device_id: DeviceIdType,
    temperature: Arc<RwLock<CelsiusDegree>>,
    #[allow(dead_code)]
    emulator_handle: thread::JoinHandle<()>,
    device_msg_tcp_handler: Option<thread::JoinHandle<()>>,
    device_msg_handler: Option<thread::JoinHandle<()>>,
    udp_reporter_handler: Option<thread::JoinHandle<()>>,
}

impl Display for SmartThermometer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SmartThermometer: {}", self.name)
    }
}

impl PartialEq for SmartThermometer {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for SmartThermometer {}

impl SmartThermometer {
    pub fn new<L>(transport: HomeTransport<L>, name: impl Into<String>) -> Self {
        let rng = rand::thread_rng().gen_range(10.0..30.0);
        let temperature = Arc::new(RwLock::new(rng.into()));
        let temperature_clone = temperature.clone();

        let device_id = transport.write().unwrap().generate_device_id();

        let mut t = SmartThermometer {
            name: name.into(),
            device_id: device_id.clone(),
            temperature,
            device_msg_handler: None,
            device_msg_tcp_handler: None,
            udp_reporter_handler: None,
            emulator_handle: thread::spawn(move || {
                loop {
                    {
                        let mut rng = rand::thread_rng();
                        let temp_diff = rng.gen_range(-0.01..1.0);
                        let mut temperature = temperature_clone.write().unwrap();
                        *temperature += temp_diff;
                    }

                    std::thread::sleep(std::time::Duration::from_secs(3));
                }
            }),
        };

        let transport = transport.write().unwrap();
        let listeners = transport.get_device_commands_listeners(&device_id);

        if let Some((device_msg_handler, receiver, to_thread_sender)) =
            transport.start_device_msg_listener_thread(listeners)
        {
            t.device_msg_tcp_handler = Some(device_msg_handler);

            t.start_device_msg_handler(receiver, to_thread_sender, t.temperature.clone());
        }

        t.udp_reporter_handler = Some(start_udp_reporter(t.temperature.clone(), device_id.clone()));

        t
    }

    fn start_device_msg_handler(
        &mut self,
        receiver: Option<Receiver<DeviceMessage>>,
        sender: Option<Sender<DeviceMessage>>,
        temperature_arc: Arc<RwLock<CelsiusDegree>>,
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
                    "status" => {
                        let status = format!(
                            "Device {}; current temperature: {}",
                            device_id,
                            read_temperature(temperature_arc.clone())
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

    pub fn get_device_value(&self) -> CelsiusDegree {
        read_temperature(self.temperature.clone())
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_device_id(&self) -> DeviceIdType {
        self.device_id
    }
}

impl SmartDeviceImpl for SmartThermometer {
    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_device_id(&self) -> String {
        format!("{}", self.device_id)
    }

    fn get_device_value(&self) -> String {
        match (*self.temperature).read() {
            Ok(v) => format!("{:.20} C", *v),
            Err(_) => "Unknown".to_string(),
        }
    }

    fn get_state(&self) -> String {
        "On".to_string()
    }

    fn print_state(&self) {}
}
fn read_temperature(temperature_arc: Arc<RwLock<CelsiusDegree>>) -> CelsiusDegree {
    temperature_arc.read().unwrap().clone()
}

fn start_udp_reporter(
    temperature: Arc<RwLock<CelsiusDegree>>,
    device_id: u32,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let socket = std::net::UdpSocket::bind("0.0.0.0:0").expect("Failed to bind UDP socket");
        let target_address = format!("{}:{}", UDP_REPORTS_HOST, UDP_REPORTS_PORT);

        loop {
            thread::sleep(Duration::from_secs(10));

            let status = format!(
                "Device Id:({device_id}) status: ON; Temperature: {:.4} C",
                read_temperature(temperature.clone())
            );

            if let Err(e) = socket.send_to(status.as_bytes(), &target_address) {
                eprintln!("Failed to send UDP status: {}", e);
            }
        }
    })
}
