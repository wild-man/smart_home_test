use crate::device::SmartDevice;

use std::collections::HashMap;

pub mod home_builder;
pub mod room;
pub mod room_builder;

use room::Room;

#[macro_export]
macro_rules! home_macro {
    ($($rooms:expr $(,)? $(;)?)*) => {
        crate::Home::new(vec![$($rooms),*])
    };
}

pub struct Home {
    pub rooms: HashMap<String, Room>,
}

impl Home {
    pub fn new(rooms: Vec<Room>) -> Self {
        Home {
            rooms: HashMap::from_iter(rooms.into_iter().map(|room| (room.name.clone(), room))),
        }
    }

    pub fn total_rooms(&self) -> usize {
        self.rooms.len()
    }

    pub fn get_room(&self, name: impl Into<String>) -> Option<&Room> {
        self.rooms.get(&name.into())
    }

    pub fn get_room_mut(&mut self, name: impl Into<String>) -> Option<&mut Room> {
        self.rooms.get_mut(&name.into())
    }

    pub fn print_home_state(&self) {
        for (_i, room) in self.rooms.iter() {
            println!("Room: {}", room.name);
            room.print_room_state();
        }
    }

    pub fn find_smart_device(
        &self,
        room: impl Into<String>,
        device: impl Into<String>,
    ) -> Result<&SmartDevice, String> {
        let room = self.get_room(room).ok_or("invalid room")?;
        let device = room.get_device(device).ok_or("invalid device")?;

        Ok(device)
    }

    pub fn find_smart_device_mut(
        &mut self,
        room: impl Into<String>,
        device: impl Into<String>,
    ) -> Result<&mut SmartDevice, String> {
        let room = self.get_room_mut(room).ok_or("invalid room")?;
        let device = room.get_device_mut(device).ok_or("invalid room")?;

        Ok(device)
    }

    pub fn len(&self) -> usize {
        self.rooms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rooms.is_empty()
    }

    pub fn add_room(&mut self, room: Room) -> Result<(), String> {
        if self.rooms.contains_key(&room.name) {
            Err(format!("Room with name '{}' already exists", room.name))
        } else {
            self.rooms.insert(room.name.clone(), room);
            Ok(())
        }
    }
}
