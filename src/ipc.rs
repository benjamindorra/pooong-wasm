use bevy::prelude::*;

#[derive(Message)]
pub struct RoundEnd;

#[derive(Message)]
pub struct RoundStart;

#[derive(EntityEvent)]
pub struct BallMoved {
    pub entity: Entity,
}

#[derive(States, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameState {
    StartMenu,
    MultiplayerMenu,
    ConnectingMenu,
    Game,
}

#[derive(Resource)]
pub struct SessionId(pub String);
