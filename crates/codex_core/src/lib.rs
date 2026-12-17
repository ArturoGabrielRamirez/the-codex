use bevy::prelude::*;

/// La identidad de diseño no depende del Entity que asigne Bevy al crear la sala.
#[derive(Component)]
pub struct Inspectable {
    pub id: &'static str,
    pub material: &'static str,
    pub hardness: u8,
}

#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub enum Simulation {
    #[default]
    Running,
    Paused,
}
