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

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
                    primary_window: Some(Window {
                        // fill the entire browser window
                        fit_canvas_to_parent: true,
                        // don't hijack keyboard shortcuts like F5, F6, F12, Ctrl+R etc.
                        prevent_default_event_handling: false,
                        ..default()
                    }),
                    ..default()
                }))
        .insert_state(GameState::StartMenu)
        .add_plugins(start_menu::plugin)
        .add_plugins(multiplayer_menu::plugin)
        .add_plugins(connecting_menu::plugin)
        .add_plugins(ping_pong_mode::plugin)
        .add_plugins(GgrsPlugin::<Config>::default())
        .run();
}
