use smart_home_lib::device::SmartDevice;
use smart_home_lib::device::{socket::SmartSocket, thermometer::SmartThermometer};
use std::sync::{Arc, RwLock};
use std::{thread, time::Duration};

use smart_home_lib::{
    home::{Home, room::Room},
    home_macro, room_macro, socket_macro, therm_macro,
};

fn main() {
    use smart_home_lib::transport::{HomeTransport, tcp::TcpTransportListeners, tcp::Transport};

    println!("Create new Home from macro:");

    let transport = Transport::new();

    let tr: HomeTransport<TcpTransportListeners> = Arc::new(RwLock::new(transport));

    let s2: SmartSocket = socket_macro!(tr, "s2");
    s2.turn_on();
    let s2: SmartDevice = s2.into();

    let r: Room = room_macro!("Room1"=> socket_macro!(tr, "s3"));

    let home = home_macro!(
        r
        room_macro!("Room1" => socket_macro!(tr, "s1")),
        room_macro!("Room2" => socket_macro!(tr, "s1"), s2, socket_macro!(tr, "s3")),
        room_macro!("Room3" => therm_macro!(tr, "t2"))
    );

    loop {
        home.print_home_state();
        thread::sleep(Duration::from_millis(3000));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smart_home_lib::transport::{
        DeviceMessage, HomeTransport,
        mpsc::{MscpTransportListeners, Transport},
    };

    #[test]
    fn test_messgae_channels() {
        let transport = Transport::new();
        let tr: HomeTransport<MscpTransportListeners> = Arc::new(RwLock::new(transport));

        let s1: SmartSocket = socket_macro!(tr, "s1");
        let s1: SmartDevice = s1.into();

        let s2: SmartSocket = socket_macro!(tr, "s2");
        s2.turn_on();
        let s2: SmartDevice = s2.into();

        let _home = home_macro!(
            room_macro!("Room1" => s1),
            room_macro!("Room2" => s2),
            room_macro!("Room3" => therm_macro!(tr, "t1"))
        );

        for s in tr.read().unwrap().get_device_senders().iter() {
            let msg = DeviceMessage("test message".to_string());
            assert!(s.send(msg).is_ok());
        }
    }
}
