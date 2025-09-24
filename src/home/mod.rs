pub mod room;

use room::Room;

// Home
pub struct Home {
    rooms: Vec<Room>,
}

impl Home {
    pub fn new(rooms: Vec<Room>) -> Self {
        Home { rooms }
    }

    pub fn get_room(&self, index: usize) -> &Room {
        self.rooms.get(index).expect("Room index out of bounds")
    }

    pub fn get_room_mut(&mut self, index: usize) -> &mut Room {
        self.rooms.get_mut(index).expect("Room index out of bounds")
    }

    pub fn print_home_state(&self) {
        for (i, room) in self.rooms.iter().enumerate() {
            println!("Room {}:", i + 1);
            room.print_room_state();
        }
    }

    pub fn len(&self) -> usize {
        self.rooms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rooms.is_empty()
    }
}
