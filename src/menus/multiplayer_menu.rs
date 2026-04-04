use crate::ipc::*;
use crate::menus::utils::*;
use bevy::prelude::*;
use rand::distr::{Alphanumeric, SampleString};

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(GameState::MultiplayerMenu),
        (
            clear_menu,
            spawn_camera2d,
            spawn_text_zone,
            spawn_connect_button,
        )
            .chain(),
    );
    //let text = Alphanumeric.sample_string(&mut rand::rng(), 10);
    let text = String::from("pooong");
    app.insert_resource(SessionId(text));
}

fn spawn_text_zone(mut commands: Commands, session_id: Res<SessionId>) {
    commands
        .spawn(Node { ..default() })
        .with_children(|parent| {
            parent.spawn(text_zone(session_id.0.clone()));
        });
}

fn text_zone(text: String) -> impl Bundle {
    (
        Label,
        Node {
            width: Val::Px(500.),
            height: Val::Px(50.),
            grid_column: GridPlacement::start_end(1, 3),
            grid_row: GridPlacement::start_end(4, 5),
            ..default()
        },
        children![
            Text::new(text),
            TextFont {
                font_size: 40.0,
                ..default()
            },
        ],
    )
}

fn copy_game_id() {}

fn spawn_copy_button() {}

fn copy_button() {}

fn to_connecting_menu(_clicks: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::ConnectingMenu);
}

fn spawn_connect_button(mut commands: Commands) {
    commands
        .spawn(Node { ..default() })
        .with_children(|parent| {
            parent.spawn(connect_button()).observe(to_connecting_menu);
        });
}

fn connect_button() -> impl Bundle {
    (
        Button,
        Node {
            width: Val::Px(50.0),
            height: Val::Px(50.0),
            border: UiRect::all(Val::Px(5.0)),
            grid_column: GridPlacement::start_end(4, 5),
            grid_row: GridPlacement::start_end(4, 5),
            ..default()
        },
        BorderColor::all(Color::srgb(1.0, 1.0, 1.0)),
        children![
            Text::new("c"),
            TextFont {
                font_size: 40.0,
                ..default()
            },
        ],
    )
}
