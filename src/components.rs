use bevy::prelude::*;

#[derive(Resource, Clone)]
pub struct RulesTimer(pub Timer);

#[derive(Component, Clone)]
pub struct Speed {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Component)]
pub struct Fall;

#[derive(Component)]
pub struct Collision;

#[derive(Component)]
pub struct PlayerControl;

#[derive(Component, Clone, Copy)]
pub struct Player(pub usize);

#[derive(Component)]
pub struct Dynamic;

pub enum Rule {
    ChangeActivePlayer,
    AddBouncePlayer1Side,
    AddBouncePlayer2Side,
    AddBounceNet,
    GroundCollision,
}

#[derive(Component)]
pub struct ApplyRule(pub Rule);

#[derive(Component)]
pub struct NumExchanges(pub u16);

#[derive(Component)]
pub struct NumBounces {
    pub player1: u8,
    pub player2: u8,
    pub net: u8,
    pub ground: u8,
}

#[derive(Component)]
pub struct ActivePlayer(pub u8);

#[derive(Component)]
pub struct NumPoints(pub u8);

#[derive(Component)]
pub struct EndRound(pub bool);
