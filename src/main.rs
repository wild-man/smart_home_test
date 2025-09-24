use first_lib::{
    device::SmartDevice, device::socket::SmartSocket, device::thermometer::SmartThermometer,
    home::Home, home::room::Room,
};

fn main() {
    // Create smart devices
    let thermometer1 = SmartThermometer::new();
    let mut socket1 = SmartSocket::new();
    socket1.turn_on();
    let thermometer2 = SmartThermometer::new();
    let mut socket2 = SmartSocket::new();
    socket2.turn_off();

    // Create rooms with smart devices
    let room1 = Room::new(vec![
        SmartDevice::Thermometer(thermometer1),
        SmartDevice::Socket(socket1),
    ]);
    let room2 = Room::new(vec![
        SmartDevice::Thermometer(thermometer2),
        SmartDevice::Socket(socket2),
    ]);

    // Create a home with rooms
    let home = Home::new(vec![room1, room2]);

    // Print the state of the home
    println!("Initial Home State:");
    home.print_home_state();

    // Demonstrate getting a mutable reference and changing a device state
    println!("Changing state of a socket in Room 1...");
    let mut home_mut = home;
    if let SmartDevice::Socket(socket) = home_mut.get_room_mut(0).get_device_mut(1) {
        socket.turn_off();
    }

    println!("Updated Home State:");
    home_mut.print_home_state();
}
