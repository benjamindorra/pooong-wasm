pub mod controls;
pub mod physics;
pub mod rules;
pub mod scene;
pub mod ui;
use crate::components::*;
use crate::ipc::*;
use crate::menus::utils::clear_menu;
use bevy::prelude::*;
use bevy_ggrs::{ReadInputs, RollbackApp};
use controls::player_control;
use physics::Physics;
use rules::Rules;
use ui::UI;

pub fn plugin(app: &mut App) {
    app.add_plugins(Physics)
        .add_plugins(Rules)
        .add_plugins(UI)
        .rollback_component_with_clone::<Transform>()
        .rollback_component_with_clone::<Speed>()
        .rollback_component_with_copy::<Player>()
        .add_systems(ReadInputs, player_control)
        .add_systems(
            OnEnter(GameState::Game),
            (clear_menu, scene::setup_ping_pong_scene).chain(),
        );
}
