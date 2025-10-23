use std::{collections::HashMap, marker::PhantomData};

use crate::{
    device::{
        SmartDeviceBuilder, SmartDeviceType, socket::SmartSocket, thermometer::SmartThermometer,
    },
    home::{Home, room::Room, room_builder::RoomBuilder},
    transport::HomeTransport,
};

type BoxedDeviceCallback = Box<dyn Fn(&SmartDeviceBuilder) -> ()>;

pub trait HomeState {}

pub struct HomeStateNew {}
pub struct HomeStateWithRoom {}

impl HomeState for HomeStateNew {}
impl HomeState for HomeStateWithRoom {}

pub struct HomeBuilder<T: HomeState> {
    rooms: HashMap<String, Vec<SmartDeviceBuilder>>,
    callbacks: HashMap<String, Vec<BoxedDeviceCallback>>,
    state: std::marker::PhantomData<T>,
}

impl HomeBuilder<HomeStateNew> {
    pub fn new() -> HomeBuilder<HomeStateNew> {
        HomeBuilder {
            rooms: HashMap::new(),
            callbacks: HashMap::new(),
            state: PhantomData,
        }
    }

    pub fn with_room(mut self) -> HomeBuilder<HomeStateWithRoom> {
        self.state = PhantomData;
        HomeBuilder {
            rooms: self.rooms,
            callbacks: self.callbacks,
            state: PhantomData,
        }
    }

    pub fn add_room(mut self, room_name: impl Into<String>) -> RoomBuilder {
        let name: String = room_name.into();
        self.rooms.entry(name.clone()).or_insert(vec![]);
        RoomBuilder::new(self.with_room(), name)
    }
}

impl HomeBuilder<HomeStateWithRoom> {
    pub fn add_callback<F: Fn(&SmartDeviceBuilder) -> () + 'static>(
        mut self,
        room: impl Into<String>,
        callback: F,
    ) -> RoomBuilder {
        let room = room.into();
        let boxed_callback = Box::new(callback);
        self.callbacks
            .entry(room.clone())
            .or_insert(vec![])
            .push(boxed_callback);
        RoomBuilder::new(self, room)
    }

    pub fn add_room(mut self, room_name: impl Into<String>) -> RoomBuilder {
        let name: String = room_name.into();
        self.rooms.entry(name.clone()).or_insert(vec![]);
        RoomBuilder::new(self, name)
    }

    pub fn add_device(
        mut self,
        room: impl Into<String>,
        device: SmartDeviceBuilder,
    ) -> RoomBuilder {
        let room = room.into();
        let devs = self.rooms.entry(room.clone()).or_insert(vec![]);

        match self.callbacks.get(&room) {
            Some(subs) => {
                for callback in subs {
                    callback(&device);
                }
            }
            None => {}
        }
        devs.push(device);

        RoomBuilder::new(self, room)
    }

    pub fn build<L>(self, transport: HomeTransport<L>) -> Home {
        let mut home = Home::new(vec![]);

        self.rooms.iter().for_each(|(room, devices)| {
            let devs = devices
                .iter()
                .map(|d| match d.device_type {
                    SmartDeviceType::Socket => SmartSocket::new(transport.clone(), &d.name).into(),
                    SmartDeviceType::Thermometer => {
                        SmartThermometer::new(transport.clone(), &d.name).into()
                    }
                })
                .collect();

            let room = Room::new(room.clone(), devs);
            let _ = home.add_room(room);
        });

        home
    }
}
