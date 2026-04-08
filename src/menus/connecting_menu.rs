use crate::ipc::*;
use crate::{config::Config, ipc::GameState};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use bevy_ggrs::ggrs;
use bevy_matchbox::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::ConnectingMenu), start_matchbox_socket);
    app.add_systems(
        Update,
        wait_for_players.run_if(in_state(GameState::ConnectingMenu)),
    );
    app.add_systems(
        EguiPrimaryContextPass,
        spawn_connecting_spinner.run_if(in_state(GameState::ConnectingMenu)),
    );
}

// From https://johanhelsing.studio/posts/extreme-bevy
pub fn start_matchbox_socket(mut commands: Commands, session_id: Res<SessionId>) {
    let room_url = format!("ws://127.0.0.1:3536/{}?next=2", session_id.0);
    info!("connecting to matchbox server: {room_url}");
    commands.insert_resource(MatchboxSocket::new_unreliable(room_url));
}

pub fn wait_for_players(
    mut socket: ResMut<MatchboxSocket>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if socket.get_channel(0).is_err() {
        return; // we've already started
    }

    // Check for new connections
    socket.update_peers();
    let players = socket.players();

    let num_players = 2;
    if players.len() < num_players {
        return; // wait for more players
    }

    info!("All peers have joined, going in-game");

    // create a GGRS P2P session
    let mut session_builder = ggrs::SessionBuilder::<Config>::new()
        .with_num_players(num_players)
        .with_input_delay(2);

    for (i, player) in players.into_iter().enumerate() {
        session_builder = session_builder
            .add_player(player, i)
            .expect("failed to add player");
    }

    // move the channel out of the socket (required because GGRS takes ownership of it)
    let channel = socket.take_channel(0).unwrap();

    // start the GGRS session
    let ggrs_session = session_builder
        .start_p2p_session(channel)
        .expect("failed to start session");

    commands.insert_resource(bevy_ggrs::Session::P2P(ggrs_session));

    //Switch to game
    next_state.set(GameState::Game);
}

fn spawn_connecting_spinner(mut contexts: EguiContexts) -> Result {
    let ctx = contexts.ctx_mut()?;
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.spinner();
    });
    Ok(())
}
