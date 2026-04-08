use crate::components::*;
use crate::ipc::*;
use bevy::prelude::*;
use bevy_ggrs::GgrsSchedule;

pub struct UI;

impl Plugin for UI {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), ui_setup);
        app.add_systems(
            GgrsSchedule,
            update_scores.run_if(in_state(GameState::Game)),
        );
    }
}

fn ui_setup(mut commands: Commands) {
    commands.spawn(scoreboard("0 | 0".to_string()));
}

fn update_scores(
    time: Res<Time>,
    mut timer: ResMut<RulesTimer>,
    players_query: Query<(&Player, &NumPoints)>,
    mut scoreboard_query: Query<&mut Text>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        let mut player1_score: u8 = 0;
        let mut player2_score: u8 = 0;
        for (player, num_points) in &players_query {
            match player.0 {
                0 => player1_score = num_points.0.clone(),
                1 => player2_score = num_points.0.clone(),
                _ => {}
            }
        }
        for mut scoreboard_text in &mut scoreboard_query {
            **scoreboard_text = format!("{player1_score} | {player2_score}");
        }
    }
}

fn scoreboard(text: String) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: 60.0,
            ..default()
        },
        TextColor(Color::srgb(0.9, 0.9, 0.9)),
        TextShadow::default(),
    )
}
