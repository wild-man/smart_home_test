use std::env;
use std::io::prelude::*;
use std::net::TcpStream;

use smart_home_lib::transport::tcp;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();

    match (args.get(1), args.get(2)) {
        (Some(port), Some(in_cmd)) => {
            let mut stream = TcpStream::connect(format!("{}:{}", tcp::LISTEN_HOST, port))?;

            let command = format!("{}{}\r\n", tcp::HANDSHAKE_STRING, in_cmd).into_bytes();
            // dbg!(&command);
            stream.write_all(&command)?;

            let mut buffer = Vec::new();
            stream.read_to_end(&mut buffer)?;
            let response = String::from_utf8_lossy(&buffer);
            println!("{}", response);

            Ok(())
        }
        _ => {
            println!("usage: <port> command");
            return Ok(());
        }
    }
} // the stream is closed here
