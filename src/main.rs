pub mod components;
pub mod config;
pub mod ipc;
pub mod ping_pong_mode;
pub mod start_menu;
use bevy::prelude::*;
use bevy_ggrs::{GgrsPlugin, ReadInputs, RollbackApp};
use components::*;
use config::*;
use ipc::*;
use ping_pong_mode::{
    controls::player_control, physics::Physics, rules::Rules, scene::setup_ping_pong_scene, ui::UI,
};
use start_menu::{setup_start_menu, start_matchbox_socket, wait_for_players};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_state(GameState::StartMenu)
        .add_plugins(Rules)
        .add_plugins(UI)
        .add_plugins(GgrsPlugin::<Config>::default())
        .rollback_component_with_clone::<Transform>()
        .rollback_component_with_clone::<Speed>()
        .rollback_component_with_copy::<Player>()
        .add_systems(ReadInputs, player_control)
        .add_plugins(Physics)
        .add_systems(Startup, start_matchbox_socket)
        .add_systems(OnEnter(GameState::Game), setup_ping_pong_scene)
        .add_systems(
            Update,
            setup_start_menu.run_if(in_state(GameState::StartMenu)),
        )
        .add_systems(Update, wait_for_players)
        .run();
}
