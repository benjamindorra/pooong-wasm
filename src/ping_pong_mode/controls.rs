use crate::components::*;
use crate::config::*;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy_ggrs::LocalInputs;
use bevy_ggrs::LocalPlayers;
use bevy_ggrs::PlayerInputs;

pub fn player_control(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    local_players: Res<LocalPlayers>,
    mut commands: Commands,
) {
    let mut local_inputs = HashMap::new();

    for handle in &local_players.0 {
        let mut input: u8 = 0;

        if keyboard_input.pressed(KeyCode::KeyA) {
            input = INPUT_LEFT;
        }

        if keyboard_input.pressed(KeyCode::KeyD) {
            input = INPUT_RIGHT;
        }

        if keyboard_input.pressed(KeyCode::KeyW) {
            input = INPUT_FORWARD;
        }

        if keyboard_input.pressed(KeyCode::KeyS) {
            input = INPUT_BACKWARD;
        }

        if keyboard_input.pressed(KeyCode::Space) {
            input = INPUT_UP;
        }

        if keyboard_input.pressed(KeyCode::ControlLeft) {
            input = INPUT_DOWN;
        }

        local_inputs.insert(*handle, input);
    }
    commands.insert_resource(LocalInputs::<Config>(local_inputs));
}

pub fn player_movement(
    inputs: Res<PlayerInputs<Config>>,
    mut players_query: Query<(&mut Speed, &Player), With<Player>>,
) {
    for (mut speed, player_id) in &mut players_query {
        let (input, _) = inputs[player_id.0];

        if input & INPUT_UP != 0 {
            speed.y = 10.;
        } else if input & INPUT_DOWN != 0 {
            speed.y = -10.;
        } else {
            speed.y = 0.;
        }

        if input & INPUT_RIGHT != 0 {
            speed.x = 10.;
        } else if input & INPUT_LEFT != 0 {
            speed.x = -10.;
        } else {
            speed.x = 0.;
        }

        if input & INPUT_BACKWARD != 0 {
            speed.z = 10.;
        } else if input & INPUT_FORWARD != 0 {
            speed.z = -10.;
        } else {
            speed.z = 0.;
        }

        // Correct for the opposite orientation of player 1
        if player_id.0 == 1 {
            speed.x = -speed.x;
            speed.z = -speed.z;
        }
    }
}
