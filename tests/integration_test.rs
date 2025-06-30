use first_lib::{
    device::{SmartDevice, socket::SmartSocket, thermometer::SmartThermometer},
    home::{Home, room::Room},
};

#[test]
fn test_smart_thermometer_new() {
    let thermometer = SmartThermometer::new();
    assert!(thermometer.get_temperature() >= 15.0 && thermometer.get_temperature() <= 30.0);
}

#[test]
fn test_smart_thermometer_get_temperature() {
    let thermometer = SmartThermometer::new();
    let temp = thermometer.get_temperature();
    assert!(temp >= 15.0 && temp <= 30.0);
}

#[test]
fn test_smart_socket_new() {
    let socket = SmartSocket::new();
    assert!(!socket.get_state());
    assert_eq!(socket.get_power_consumption(), 0.0);
}

#[test]
fn test_smart_socket_turn_on() {
    let mut socket = SmartSocket::new();
    socket.turn_on();
    assert!(socket.get_state());
    assert!(socket.get_power_consumption() >= 10.0 && socket.get_power_consumption() <= 1000.0);
}

#[test]
fn test_smart_socket_turn_off() {
    let mut socket = SmartSocket::new();
    socket.turn_on(); // Turn on first to ensure it can be turned off
    socket.turn_off();
    assert!(!socket.get_state());
    assert_eq!(socket.get_power_consumption(), 0.0);
}

#[test]
fn test_smart_socket_get_state() {
    let mut socket = SmartSocket::new();
    assert!(!socket.get_state());
    socket.turn_on();
    assert!(socket.get_state());
}

#[test]
fn test_smart_socket_get_power_consumption() {
    let mut socket = SmartSocket::new();
    assert_eq!(socket.get_power_consumption(), 0.0);
    socket.turn_on();
    assert!(socket.get_power_consumption() >= 10.0 && socket.get_power_consumption() <= 1000.0);
}

#[test]
fn test_room_new() {
    let thermometer = SmartThermometer::new();
    let socket = SmartSocket::new();
    let devices = vec![
        SmartDevice::Thermometer(thermometer),
        SmartDevice::Socket(socket),
    ];
    let room = Room::new(devices);
    assert_eq!(room.len(), 2);
}

#[test]
#[should_panic(expected = "Device index out of bounds")]
fn test_room_get_device_panic() {
    let room = Room::new(vec![]);
    room.get_device(0);
}

#[test]
fn test_room_get_device() {
    let thermometer = SmartThermometer::new();
    let devices = vec![SmartDevice::Thermometer(thermometer)];
    let room = Room::new(devices);
    if let SmartDevice::Thermometer(_) = room.get_device(0) {
        // Test passed
    } else {
        panic!("Expected a thermometer");
    }
}

#[test]
#[should_panic(expected = "Device index out of bounds")]
fn test_room_get_device_mut_panic() {
    let mut room = Room::new(vec![]);
    room.get_device_mut(0);
}

#[test]
fn test_room_get_device_mut() {
    let thermometer = SmartThermometer::new();
    let devices = vec![SmartDevice::Thermometer(thermometer)];
    let mut room = Room::new(devices);
    if let SmartDevice::Thermometer(_) = room.get_device_mut(0) {
        // Test passed
    } else {
        panic!("Expected a thermometer");
    }
}

#[test]
fn test_home_new() {
    let room = Room::new(vec![]);
    let rooms = vec![room];
    let home = Home::new(rooms);
    assert_eq!(home.len(), 1);
}

#[test]
#[should_panic(expected = "Room index out of bounds")]
fn test_home_get_room_panic() {
    let home = Home::new(vec![]);
    home.get_room(0);
}

#[test]
fn test_home_get_room() {
    let room = Room::new(vec![]);
    let rooms = vec![room];
    let home = Home::new(rooms);
    let _ = home.get_room(0);
}

#[test]
#[should_panic(expected = "Room index out of bounds")]
fn test_home_get_room_mut_panic() {
    let mut home = Home::new(vec![]);
    home.get_room_mut(0);
}

#[test]
fn test_home_get_room_mut() {
    let room = Room::new(vec![]);
    let rooms = vec![room];
    let mut home = Home::new(rooms);
    let _ = home.get_room_mut(0);
}
