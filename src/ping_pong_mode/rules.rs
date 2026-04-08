use crate::components::*;
use crate::config::*;
use crate::ipc::*;
use crate::ping_pong_mode::physics::check_collision;
use bevy::prelude::*;

pub struct Rules;

impl Plugin for Rules {
    fn build(&self, app: &mut App) {
        app.insert_resource(RulesTimer(Timer::from_seconds(
            RULES_DELTA,
            TimerMode::Repeating,
        )));
        app.add_message::<RoundStart>();
        app.add_message::<RoundEnd>();
        app.add_systems(OnEnter(GameState::Game), start_game);
        app.add_systems(
            Update,
            (collision_rules, modify_points, round_ender, round_starter)
                .chain()
                .run_if(in_state(GameState::Game)),
        );
    }
}

fn start_game(player_object_query: Query<&mut NumPoints>, mut message: MessageWriter<RoundStart>) {
    init_scores(player_object_query);
    message.write(RoundStart);
}

fn init_scores(player_object_query: Query<&mut NumPoints>) {
    for mut num_points in player_object_query {
        num_points.0 = 0;
    }
}

fn collision_rules(
    time: Res<Time>,
    mut timer: ResMut<RulesTimer>,
    mut ball_query: Query<
        (
            &Transform,
            &mut NumBounces,
            &mut NumExchanges,
            &mut ActivePlayer,
        ),
        (With<Collision>, With<Dynamic>, Without<ApplyRule>),
    >,
    rule_query: Query<(&Transform, &ApplyRule), With<Collision>>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        for (ball, mut num_bounces, mut num_exchanges, mut active_player) in &mut ball_query {
            for (rule_object, apply_rule) in rule_query {
                if check_collision(ball, rule_object, COLLISION_MIN_DIST, false).0 {
                    match apply_rule.0 {
                        Rule::ChangeActivePlayer => {
                            // Switch player between 0 and 1
                            active_player.0 = (active_player.0 + 1) % 2;
                            num_bounces.player1 = 0;
                            num_bounces.player2 = 0;
                            num_bounces.net = 0;
                            num_exchanges.0 += 1;
                        }
                        Rule::AddBouncePlayer1Side => num_bounces.player1 += 1,
                        Rule::AddBouncePlayer2Side => num_bounces.player2 += 1,
                        Rule::AddBounceNet => num_bounces.net += 1,
                        Rule::GroundCollision => num_bounces.ground += 1,
                    }
                }
            }
        }
    }
}

fn modify_points(
    time: Res<Time>,
    mut timer: ResMut<RulesTimer>,
    mut ball_query: Query<
        (&NumBounces, &ActivePlayer, &mut EndRound),
        (With<Collision>, With<Dynamic>, Without<ApplyRule>),
    >,
    mut players_query: Query<(&Player, &mut NumPoints), With<PlayerControl>>,
) {
    // Initialize winner as None
    let mut winner: Option<usize> = None;
    if timer.0.tick(time.delta()).just_finished() {
        for (num_bounces, active_player, mut end_round) in &mut ball_query {
            if num_bounces.ground >= 1 {
                if active_player.0 == 0 {
                    if num_bounces.player1 == 1 && num_bounces.player2 >= 1 {
                        winner = Some(0);
                    } else {
                        winner = Some(1);
                    }
                }
                if active_player.0 == 1 {
                    if num_bounces.player2 == 1 && num_bounces.player1 >= 1 {
                        winner = Some(1);
                    } else {
                        winner = Some(0);
                    }
                }
            }
            if num_bounces.player1 >= 2 {
                if active_player.0 == 1 && num_bounces.player2 == 1 {
                    winner = Some(1);
                } else {
                    winner = Some(0);
                }
            }
            if num_bounces.player2 >= 2 {
                if active_player.0 == 0 && num_bounces.player1 == 1 {
                    winner = Some(0);
                } else {
                    winner = Some(1);
                }
            }
            match winner {
                Some(_) => end_round.0 = true,
                None => {}
            }
        }

        // Update points counts if appropriate
        // Also notify to end the current round
        match winner {
            Some(player_wins_round) => {
                for (player, mut num_points) in &mut players_query {
                    if player.0 == player_wins_round {
                        num_points.0 += 1;
                    }
                }
            }
            None => {}
        }
    }
}

fn round_ender(
    time: Res<Time>,
    mut timer: ResMut<RulesTimer>,
    mut commands: Commands,
    ball_query: Query<(Entity, &EndRound), (With<Collision>, With<Dynamic>)>,
    mut message: MessageWriter<RoundStart>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        for (entity, end_round) in ball_query {
            if end_round.0 {
                commands.entity(entity).despawn();
                message.write(RoundStart);
            }
        }
    }
}

fn round_starter(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut players_query: Query<
        (&mut Transform, &Player, &NumPoints),
        (With<PlayerControl>, Without<Camera3d>),
    >,
    mut cameras_query: Query<(&mut Transform, &Player), (With<Camera3d>, Without<PlayerControl>)>,
    mut message: MessageReader<RoundStart>,
) {
    let mut total_score: u8 = 0;
    for _ in message.read() {
        // Get the score to place the ball
        // Reset the rackets and cameras positions
        for (mut player, player_id, num_points) in &mut players_query {
            for (mut camera, camera_id) in &mut cameras_query {
                total_score += num_points.0;
                // Reset players positions
                match player_id.0 {
                    0 => {
                        player.translation = PLAYER1_START_POS;
                    }
                    1 => {
                        player.translation = PLAYER2_START_POS;
                    }
                    _ => {}
                }
                // Reset camera position
                if player_id.0 == camera_id.0 {
                    match camera_id.0 {
                        0 => {
                            camera.translation = PLAYER1_CAMERA_POS;
                            camera.look_at(PLAYER1_CAMERA_POS, Vec3::Y);
                        }
                        1 => {
                            camera.translation = PLAYER2_CAMERA_POS;
                            camera.look_at(PLAYER2_CAMERA_POS, Vec3::Y);
                        }
                        _ => {}
                    }
                }
            }
        }
        let ball_pos = if total_score % 2 == 0 {
            BALL_START_POS_PAIR_ROUND
        } else {
            BALL_START_POS_ODD_ROUND
        };
        // Spawn the Ball
        commands.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.5, 0.))),
            MeshMaterial3d(materials.add(StandardMaterial {
                ..Default::default()
            })),
            Transform::from_translation(ball_pos).with_scale(Vec3::new(0.5, 0.5, 0.5)),
            Speed {
                x: BALL_START_VEL.x,
                y: BALL_START_VEL.y,
                z: BALL_START_VEL.z,
            },
            Dynamic,
            Collision,
            ActivePlayer(0),
            NumExchanges(0),
            NumBounces {
                player1: 0,
                player2: 0,
                net: 0,
                ground: 0,
            },
            EndRound(false),
        ));
    }
}
