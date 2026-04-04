use crate::ipc::GameState;
use crate::menus::utils::*;
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(GameState::StartMenu),
        (clear_menu, spawn_camera2d, spawn_multiplayer_button).chain(),
    );
}

fn to_multiplayer_menu(_click: On<Pointer<Click>>, mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::MultiplayerMenu);
}

fn spawn_multiplayer_button(mut commands: Commands) {
    commands
        .spawn(Node { ..default() })
        .with_children(|parent| {
            parent
                .spawn(menu_button("Multiplayer".to_string()))
                .observe(to_multiplayer_menu);
        });
}

fn menu_button(text: String) -> impl Bundle {
    (
        Button,
        Node {
            width: Val::Px(200.0),
            height: Val::Px(75.0),
            border: UiRect::all(Val::Px(5.0)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderColor::all(Color::srgb(1., 0., 0.)),
        /*children![
            Text::new(text),
            TextFont {
                font_size: 40.0,
                ..default()
            },
        ],*/
    )
}
