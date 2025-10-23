use crate::{
    device::SmartDeviceBuilder,
    home::{
        Home,
        home_builder::{HomeBuilder, HomeStateWithRoom},
    },
    transport::HomeTransport,
};

pub struct RoomBuilder {
    name: String,
    home: HomeBuilder<HomeStateWithRoom>,
}

impl RoomBuilder {
    pub fn new(home: HomeBuilder<HomeStateWithRoom>, name: impl Into<String>) -> Self {
        RoomBuilder {
            name: name.into(),
            home: home,
        }
    }

    pub fn add_device(self, device: SmartDeviceBuilder) -> Self {
        self.home.add_device(self.name, device)
    }

    pub fn add_room(self, room_name: impl Into<String>) -> RoomBuilder {
        self.home.add_room(room_name)
    }

    pub fn add_callback<F: Fn(&SmartDeviceBuilder) -> () + 'static>(self, callback: F) -> Self {
        self.home.add_callback(self.name, callback)
    }

    pub fn build<L>(self, transport: HomeTransport<L>) -> Home {
        // dbg!(&self);
        self.home.build(transport)
    }
}
