use smart_home_lib::transport::tcp::{HANDSHAKE_STRING, LISTEN_HOST};
use smart_home_lib::transport::{START_PORT, UDP_REPORTS_HOST, UDP_REPORTS_PORT};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout; // Import AsyncWriteExt for write_all

#[tokio::main]
pub async fn main() {
    let devices = find_tcp_devices().await;
    dbg!(&devices);

    let tcp_request_handler = tokio::spawn(async move {
        let read_timeout = Duration::from_secs(5);
        loop {
            for device in &devices {
                let stream = TcpStream::connect(device).await;
                match stream {
                    Ok(mut stream) => {
                        let _ = stream
                            .write_all(format!("{}status\r\n", HANDSHAKE_STRING).as_bytes())
                            .await;
                        let mut device_answer = [0u8; 200];
                        match timeout(read_timeout, stream.read_exact(&mut device_answer)).await {
                            Ok(_) => {
                                println!(
                                    "device {}; answer: {}",
                                    device,
                                    String::from_utf8_lossy(&device_answer)
                                );
                            }
                            Err(e) => {
                                eprintln!("device: {}; read operation: {}", device, e);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to connect to device: {}; error: {}", device, e);
                    }
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        }
    });

    let udp_reports_handle = tokio::spawn(async move {
        use tokio::net::UdpSocket;

        let udp_addr = format!("{}:{}", UDP_REPORTS_HOST, UDP_REPORTS_PORT);
        let socket = UdpSocket::bind(&udp_addr)
            .await
            .expect("Failed to bind UDP socket");
        println!("UDP listener started on {udp_addr}");

        let mut buf = [0u8; 1024];

        loop {
            match socket.recv_from(&mut buf).await {
                Ok((len, addr)) => {
                    let received = &buf[..len];
                    println!(
                        "Received UDP report from {}: {}",
                        addr,
                        String::from_utf8_lossy(received)
                    );
                }
                Err(e) => {
                    eprintln!("Error receiving UDP data: {}", e);
                }
            }
        }
    });

    let _results = tokio::join!(tcp_request_handler, udp_reports_handle);
}

async fn find_tcp_devices() -> Vec<SocketAddr> {
    let mut p = START_PORT;
    let mut out = vec![];

    while let Ok(s) = TcpStream::connect(&format!("{}:{}", LISTEN_HOST, p)).await {
        out.push(s.peer_addr().unwrap());
        p += 1;
    }
    out
}
