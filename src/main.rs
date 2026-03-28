pub mod components;
pub mod config;
pub mod ipc;
pub mod menus;
pub mod ping_pong_mode;
use bevy::prelude::*;
use bevy_ggrs::{GgrsPlugin, ReadInputs, RollbackApp};
use components::*;
use config::*;
use ipc::*;
use menus::{connecting_menu, multiplayer_menu, start_menu};
use ping_pong_mode::{
    controls::player_control, physics::Physics, rules::Rules, scene::setup_ping_pong_scene, ui::UI,
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_state(GameState::StartMenu)
        .add_plugins(Rules)
        .add_plugins(UI)
        .add_plugins(start_menu::plugin)
        .add_plugins(multiplayer_menu::plugin)
        .add_plugins(connecting_menu::plugin)
        .add_plugins(GgrsPlugin::<Config>::default())
        .rollback_component_with_clone::<Transform>()
        .rollback_component_with_clone::<Speed>()
        .rollback_component_with_copy::<Player>()
        .add_systems(ReadInputs, player_control)
        .add_plugins(Physics)
        .add_systems(OnEnter(GameState::Game), setup_ping_pong_scene)
        .run();
}
