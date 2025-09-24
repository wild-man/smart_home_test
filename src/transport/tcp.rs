use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
    time::Duration,
};

use crate::transport::{DeviceIdType, DeviceMessage};

use super::MsgTransport;

pub type DeviceIdU32 = u32;
pub const HANDSHAKE_STRING: &str = "HELLO:";
pub const LISTEN_HOST: &str = "localhost";
pub const STREAM_READ_TIMEOUT: u64 = 5;

#[derive(Debug)]
pub struct Transport {
    _start_port: DeviceIdU32,
    current_port: DeviceIdU32,
    // device_map: HashMap<String, u16>,
}

#[derive(Debug)]
pub struct TcpTransportListeners {
    pub device_listener: TcpListener,
}

fn setup_stream_and_check_handshake(stream: &mut TcpStream) -> bool {
    if stream
        .set_read_timeout(Some(Duration::from_secs(STREAM_READ_TIMEOUT)))
        .is_err()
    {
        return false;
    }

    let mut buffer: [u8; HANDSHAKE_STRING.len()] = [0; HANDSHAKE_STRING.len()];

    return match stream.read_exact(&mut buffer) {
        Ok(_) if String::from_utf8_lossy(&buffer) == HANDSHAKE_STRING => {
            // dbg!(&buffer);
            true
        }
        Ok(_) | Err(_) => false,
    };
}

fn handle_tcp_connection(
    stream: &mut TcpStream,
    to_device: Sender<DeviceMessage>,
) -> Result<(), String> {
    let mut buffer = BufReader::new(stream);
    let mut command = String::with_capacity(1024);

    match buffer.read_line(&mut command) {
        Ok(_bytes_read) => {
            let msg = DeviceMessage(command);
            to_device.send(msg).map_err(|e| e.to_string())?;
            Ok(())
        }
        Err(e) => Err(e.to_string()),
    }
}

impl MsgTransport for Transport {
    type TransportListeners = TcpTransportListeners;

    fn generate_device_id(&mut self) -> DeviceIdType {
        let id = self.current_port;
        self.current_port += 1;
        id
    }

    fn get_device_commands_listeners(&self, device_id: &DeviceIdType) -> Self::TransportListeners {
        TcpTransportListeners {
            device_listener: TcpListener::bind(format!("{LISTEN_HOST}:{device_id}"))
                .expect(&format!("Failed to bind to: {LISTEN_HOST}:{device_id}")),
        }
    }

    fn start_device_msg_listener_thread(
        &self,
        listeners: Self::TransportListeners,
    ) -> Option<(
        JoinHandle<()>,
        Option<Receiver<DeviceMessage>>,
        Option<Sender<DeviceMessage>>,
    )> {
        let (to_device_recv, device_recv) = mpsc::channel::<DeviceMessage>();
        let (to_thread_recv, thread_recv) = mpsc::channel::<DeviceMessage>();

        let _ = thread_recv.recv_timeout(Duration::from_millis(STREAM_READ_TIMEOUT));

        let thread = thread::spawn(move || {
            for stream in listeners.device_listener.incoming() {
                println!("Incoming connection");

                match stream {
                    Ok(mut stream) => {
                        if setup_stream_and_check_handshake(&mut stream) {
                            let _ = handle_tcp_connection(&mut stream, to_device_recv.clone());
                            let _ = await_device_answer(&mut stream, &thread_recv);
                        }
                    }
                    Err(e) => eprintln!("Error accepting connection: {}", e),
                }
            }
        });

        Some((thread, Some(device_recv), Some(to_thread_recv)))
    }

    fn get_device_senders(&self) -> Vec<Sender<DeviceMessage>> {
        vec![]
    }
}

fn await_device_answer(stream: &mut TcpStream, thread_recv: &Receiver<DeviceMessage>) {
    println!("Awaiting device answer");
    match thread_recv.recv() {
        Ok(device_answer) => {
            println!("writing back device answer: {}", &device_answer.0);
            let _ = stream.write_all(device_answer.0.as_bytes()).map_err(|e| {
                eprintln!("Error writing device answer: {}", e);
            });
        }
        Err(e) => eprintln!("Error receiving device answer: {}", e),
    }
}

impl Transport {
    pub fn new() -> Self {
        // panic!("tcp");
        Transport {
            _start_port: crate::transport::START_PORT,
            current_port: crate::transport::START_PORT,
            // device_map: HashMap::new(),
        }
    }
}
