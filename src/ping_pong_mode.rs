pub mod controls;
pub mod physics;
pub mod rules;
pub mod scene;
pub mod ui;
use controls::player_control;
use physics::Physics;
use rules::Rules;
use scene::setup_ping_pong_scene;
use ui::UI;
use bevy_ggrs::{GgrsPlugin, ReadInputs, RollbackApp};
use bevy::prelude::*;
use crate::ipc::*;
use crate::menus::utils::clear_menu;
use crate::components::*;

pub (super) fn plugin(app: &mut App) {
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
