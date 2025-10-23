use smart_home_lib::device::{SmartDevice, SmartDeviceBuilder};
use smart_home_lib::device::{socket::SmartSocket, thermometer::SmartThermometer};
use smart_home_lib::home::home_builder::HomeBuilder;
use smart_home_lib::transport::HomeTransport;
use smart_home_lib::transport::tcp::{TcpTransportListeners, Transport};

use std::sync::{Arc, RwLock};
use std::thread::sleep;
use std::{thread, time::Duration};

use smart_home_lib::{
    home::{Home, room::Room},
    home_macro, room_macro, socket_macro, therm_macro,
};

use crate::reporter::Reporter;

pub fn add_device_callback(dev: &SmartDeviceBuilder) {
    println!("Fn Device added: {:?}", dev);
}

mod reporter;

fn main() {
    // build_home_from_macro();
    // build_home_from_builder();
    reporter_test();
}

#[allow(dead_code)]
fn build_home_from_builder() {
    // Builder test
    let transport = Transport::new();
    let tcp_transport: HomeTransport<TcpTransportListeners> = Arc::new(RwLock::new(transport));

    let _home = HomeBuilder::new()
        // .add_device(SmartDeviceBuilder::socket("r3s2")) // compile time error: method does not exists
        .add_room("r1")
        .add_device(SmartDeviceBuilder::socket("r3s2"))
        .add_device(SmartDeviceBuilder::thermometer("r3t1"))
        .add_callback(add_device_callback)
        .add_device(SmartDeviceBuilder::socket("r1s1"))
        .add_device(SmartDeviceBuilder::socket("r1s2"))
        .add_room("r2")
        .add_callback(|dev: &SmartDeviceBuilder| println!("Lambda Callback called on {:?}", dev))
        .add_device(SmartDeviceBuilder::thermometer("r2t1"))
        .add_device(SmartDeviceBuilder::thermometer("r2t2"))
        .build(tcp_transport);
}

#[allow(dead_code)]
fn reporter_test() {
    use reporter::Reportertable;
    let transport = Transport::new();
    let tcp_transport: HomeTransport<TcpTransportListeners> = Arc::new(RwLock::new(transport));

    let s2: SmartSocket = socket_macro!(tcp_transport, "s2");
    s2.turn_on();
    let sd2: SmartDevice = s2.into();

    let s3: SmartSocket = socket_macro!(tcp_transport, "s3");
    let sd3: SmartDevice = s3.into();

    let mut r: Room = room_macro!("Room1");

    Reporter::new().add(&r).add(&sd2).add(&sd3).report(); // empty room; but two devices in report

    let _ = r.add_device(sd2);
    let _ = r.add_device(sd3);

    let home = Home::new(vec![r]);

    loop {
        home.report();
        sleep(Duration::from_secs(5));
    }
}

#[allow(dead_code)]
fn build_home_from_macro() {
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
    use smart_home_lib::{
        device::SmartDeviceBuilder,
        home::home_builder::HomeBuilder,
        transport::{
            DeviceMessage, HomeTransport,
            mpsc::{MscpTransportListeners, Transport},
        },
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

    #[test]
    fn test_builder() {
        let transport = Transport::new();
        let tr: HomeTransport<MscpTransportListeners> = Arc::new(RwLock::new(transport));

        let home = HomeBuilder::new()
            .add_room("r1")
            .add_device(SmartDeviceBuilder::socket("r1s1"))
            .add_device(SmartDeviceBuilder::socket("r1s2"))
            .add_room("r2")
            .add_device(SmartDeviceBuilder::thermometer("r2t1"))
            .add_device(SmartDeviceBuilder::thermometer("r2t2"))
            .add_device(SmartDeviceBuilder::thermometer("r2t3"))
            .build(tr);
    }
}
