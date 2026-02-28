use bevy::platform::collections::HashMap;
use bevy::{light::PointLight, pbr::StandardMaterial, prelude::*};
use bevy_ggrs::*;
use bevy_matchbox::prelude::*;

#[derive(Resource, Clone)]
struct PhysicsTimer(Timer);

#[derive(Resource, Clone)]
struct RulesTimer(Timer);

#[derive(Component, Clone)]
struct Speed {
    x: f32,
    y: f32,
    z: f32,
}

#[derive(Component)]
struct Fall;

#[derive(Component)]
struct Collision;

#[derive(Component)]
struct PlayerControl;

#[derive(Component, Clone, Copy)]
struct Player(usize);

#[derive(Component)]
struct Dynamic;

enum Rule {
    ChangeActivePlayer,
    AddBouncePlayer1Side,
    AddBouncePlayer2Side,
    AddBounceNet,
    GroundCollision,
}

#[derive(Component)]
struct ApplyRule(Rule);

#[derive(Component)]
struct NumExchanges(u16);

#[derive(Component)]
struct NumBounces {
    player1: u8,
    player2: u8,
    net: u8,
    ground: u8,
}

#[derive(Component)]
struct ActivePlayer(u8);

#[derive(Component)]
struct NumPoints(u8);

#[derive(Component)]
struct EndRound(bool);

enum SelectAxis3D {
    X,
    Y,
    Z,
}

#[derive(Message)]
struct RoundEnd;

#[derive(Message)]
struct RoundStart;

#[derive(EntityEvent)]
struct BallMoved {
    entity: Entity,
}

const PHYSICS_DELTA: f32 = 1. / 60.;
const RULES_DELTA: f32 = 1. / 60.;
const GRAVITY_ACCEL: f32 = 9.8;
const COLLISION_MIN_DIST: f32 = 0.5;
const PLAYER1_START_POS: Vec3 = Vec3::new(0., 2., 10.);
const PLAYER2_START_POS: Vec3 = Vec3::new(0., 2., -10.);
const BALL_START_POS_PAIR_ROUND: Vec3 = Vec3::new(0., 2., 7.);
const BALL_START_POS_ODD_ROUND: Vec3 = Vec3::new(0., 2., -7.);
const BALL_START_VEL: Vec3 = Vec3::new(0., 0., 0.);
const PLAYER1_CAMERA_POS: Vec3 = Vec3::new(-3., 9., 25.);
const PLAYER2_CAMERA_POS: Vec3 = Vec3::new(3., 9., -25.);

// The first generic parameter, u8, is the input type: 4-directions + fire fits
// easily in a single byte
// The second parameter is the address type of peers: Matchbox' WebRtcSocket
// addresses are called `PeerId`s
type Config = bevy_ggrs::GgrsConfig<u8, PeerId>;

const INPUT_UP: u8 = 1 << 0;
const INPUT_DOWN: u8 = 1 << 1;
const INPUT_LEFT: u8 = 1 << 2;
const INPUT_RIGHT: u8 = 1 << 3;
const INPUT_FORWARD: u8 = 1 << 4;
const INPUT_BACKWARD: u8 = 1 << 5;

#[derive(States, Debug, Clone, PartialEq, Eq, Hash)]
enum GameState {
    StartMenu,
    Game,
}

fn main() {
    App::new()
        .insert_resource(PhysicsTimer(Timer::from_seconds(
            PHYSICS_DELTA,
            TimerMode::Repeating,
        )))
        .add_plugins(DefaultPlugins)
        .insert_state(GameState::StartMenu)
        .add_plugins(Rules)
        .add_plugins(UI)
        .add_plugins(GgrsPlugin::<Config>::default())
        .rollback_component_with_clone::<Transform>()
        .rollback_component_with_clone::<Speed>()
        .rollback_component_with_copy::<Player>()
        .add_systems(ReadInputs, player_control)
        .add_plugins(Physics)
        .add_systems(Startup, start_matchbox_socket)
        .add_systems(OnEnter(GameState::Game), setup_ping_pong_scene)
        .add_systems(
            Update,
            setup_start_menu.run_if(in_state(GameState::StartMenu)),
        )
        .add_systems(Update, wait_for_players)
        .run();
}

fn setup_start_menu(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard_input.pressed(KeyCode::Escape) {
        next_state.set(GameState::Game);
    }
}

/// From https://johanhelsing.studio/posts/extreme-bevy
fn start_matchbox_socket(mut commands: Commands) {
    let room_url = "ws://127.0.0.1:3536/pooong?next=2";
    info!("connecting to matchbox server: {room_url}");
    commands.insert_resource(MatchboxSocket::new_unreliable(room_url));
}

fn wait_for_players(mut socket: ResMut<MatchboxSocket>, mut commands: Commands) {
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
}

fn setup_ping_pong_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    local_players: Res<LocalPlayers>,
) {
    for handle in &local_players.0 {
        let start_pos = if *handle == 0 {
            PLAYER1_CAMERA_POS
        } else {
            PLAYER2_CAMERA_POS
        };
        let look_pos = if *handle == 0 {
            PLAYER1_START_POS
        } else {
            PLAYER2_START_POS
        };
        // player camera
        commands.spawn((
            Camera3d::default(),
            Transform::from_translation(start_pos).looking_at(look_pos, Vec3::Y),
            Player(*handle),
            Speed {
                x: 0.,
                y: 0.,
                z: 0.,
            },
        ));
    }

    // Table Player 1 side
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0., 0., 1.),
            ..Default::default()
        })),
        Transform::from_xyz(0., -1., 5.).with_scale(Vec3::new(10., 1., 10.)),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        Collision,
        ApplyRule(Rule::AddBouncePlayer1Side),
    ));
    // Table Player 2 side
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1., 0., 0.),
            ..Default::default()
        })),
        Transform::from_xyz(0., -1., -5.).with_scale(Vec3::new(10., 1., 10.)),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        Collision,
        ApplyRule(Rule::AddBouncePlayer2Side),
    ));
    // Net
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            ..Default::default()
        })),
        Transform::from_xyz(0., 0., 0.).with_scale(Vec3::new(10., 1., 1.)),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        Collision,
        ApplyRule(Rule::AddBounceNet),
    ));
    // Floor
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            ..Default::default()
        })),
        Transform::from_xyz(0., -10., 0.).with_scale(Vec3::new(100., 5., 200.)),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        Collision,
        ApplyRule(Rule::GroundCollision),
    ));
    // Player racket
    commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::default())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0., 0., 1.),
                ..Default::default()
            })),
            Transform::from_translation(PLAYER1_START_POS).with_scale(Vec3::new(2., 2., 0.5)),
            Speed {
                x: 0.,
                y: 0.,
                z: 0.,
            },
            Collision,
            PlayerControl,
            Player(0),
            ApplyRule(Rule::ChangeActivePlayer),
            NumPoints(0),
        ))
        .add_rollback();
    // Player2 racket
    commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::default())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(1., 0., 0.),
                ..Default::default()
            })),
            Transform::from_translation(PLAYER2_START_POS).with_scale(Vec3::new(2., 2., 0.5)),
            Speed {
                x: 0.,
                y: 0.,
                z: 0.,
            },
            Collision,
            Player(1),
            PlayerControl,
            ApplyRule(Rule::ChangeActivePlayer),
            NumPoints(0),
        ))
        .add_rollback();
    // Light
    commands.spawn((PointLight { ..default() }, Transform::from_xyz(2., 2., 1.)));
}

fn player_control(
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

fn player_movement(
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

pub struct Physics;

impl Plugin for Physics {
    fn build(&self, app: &mut App) {
        app.add_systems(
            GgrsSchedule,
            (
                player_movement,
                gravity.after(player_movement),
                bounce.after(gravity),
                apply_speed.after(bounce),
                camera_follow.after(apply_speed),
            )
                .run_if(in_state(GameState::Game)),
        );
        app.add_observer(on_ball_movement_make_fall);
    }
}

// Add gravity to the ball after it is first pushed
fn on_ball_movement_make_fall(event: On<BallMoved>, mut commands: Commands) {
    commands.entity(event.entity).insert(Fall);
}

fn gravity(
    time: Res<Time>,
    mut query: Query<&mut Speed, With<Fall>>,
    mut timer: ResMut<PhysicsTimer>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        for mut speed in &mut query {
            speed.y -= GRAVITY_ACCEL * PHYSICS_DELTA;
        }
    }
}

fn apply_speed(
    time: Res<Time>,
    mut query: Query<(&Speed, &mut Transform)>,
    mut timer: ResMut<PhysicsTimer>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        for (speed, mut transform) in &mut query {
            transform.translation.x += speed.x * PHYSICS_DELTA;
            transform.translation.y += speed.y * PHYSICS_DELTA;
            transform.translation.z += speed.z * PHYSICS_DELTA;
        }
    }
}

struct ObjectsDistances {
    x_dist: f32,
    y_dist: f32,
    z_dist: f32,
    x_bounds_size: f32,
    y_bounds_size: f32,
    z_bounds_size: f32,
    x_bounds_dist: f32,
    y_bounds_dist: f32,
    z_bounds_dist: f32,
}

fn check_collision(
    object: &Transform,
    obstacle: &Transform,
    min_dist: f32,
    get_dists: bool,
) -> (bool, Option<ObjectsDistances>) {
    let x_dist = object.translation.x - obstacle.translation.x;
    let x_bounds_size = (object.scale.x + obstacle.scale.x) / 2.;
    let x_bounds_dist = x_dist.abs() - x_bounds_size;
    let y_dist = object.translation.y - obstacle.translation.y;
    let y_bounds_size = (object.scale.y + obstacle.scale.y) / 2.;
    let y_bounds_dist = y_dist.abs() - y_bounds_size;
    let z_dist = object.translation.z - obstacle.translation.z;
    let z_bounds_size = (object.scale.z + obstacle.scale.z) / 2.;
    let z_bounds_dist = z_dist.abs() - z_bounds_size;

    let mut collision = false;
    // Check for collision with the bounding box
    if x_bounds_dist < min_dist && y_bounds_dist < min_dist && z_bounds_dist < min_dist {
        collision = true;
    }

    let mut objects_distances = None;
    if get_dists {
        objects_distances = Some(ObjectsDistances {
            x_dist,
            y_dist,
            z_dist,
            x_bounds_size,
            y_bounds_size,
            z_bounds_size,
            x_bounds_dist,
            y_bounds_dist,
            z_bounds_dist,
        });
    }

    (collision, objects_distances)
}

fn intersecting_axis_3d(x: f32, y: f32, z: f32) -> SelectAxis3D {
    if x >= y && x >= z {
        SelectAxis3D::X
    } else if y >= x && y >= z {
        SelectAxis3D::Y
    } else {
        SelectAxis3D::Z
    }
}

fn bounce(
    time: Res<Time>,
    mut dynamic_query: Query<
        (&mut Speed, &mut Transform, Entity),
        (With<Collision>, Without<PlayerControl>, With<Dynamic>),
    >,
    obstacle_query: Query<(&Speed, &Transform, Entity), (With<Collision>, Without<Dynamic>)>,
    mut timer: ResMut<PhysicsTimer>,
    mut commands: Commands,
) {
    if timer.0.tick(time.delta()).just_finished() {
        for (mut speed, mut object, object_id) in &mut dynamic_query {
            for (obstacle_speed, obstacle, obstacle_id) in &obstacle_query {
                if object_id != obstacle_id {
                    let (are_colliding, objects_distances) =
                        check_collision(&object, &obstacle, COLLISION_MIN_DIST, true);
                    let objects_distances = objects_distances.unwrap();
                    if are_colliding {
                        // Add Fall parameter at the start of the round when object is immobile
                        if speed.x == 0. && speed.y == 0. && speed.z == 0. {
                            commands.trigger(BallMoved { entity: object_id });
                        }
                        match intersecting_axis_3d(
                            objects_distances.x_bounds_dist,
                            objects_distances.y_bounds_dist,
                            objects_distances.z_bounds_dist,
                        ) {
                            SelectAxis3D::X => {
                                // Check that the moving object speed is directed towards the obstacle
                                // to avoid double trigger
                                if (speed.x * objects_distances.x_dist) < 0. {
                                    speed.x = -speed.x;
                                }
                                // If the distance is negative, set it to 0
                                // Helps avoid collision bugs
                                // TODO: improve so it follows the orientation
                                if objects_distances.x_bounds_dist < 0. {
                                    object.translation.x =
                                        obstacle.translation.x + objects_distances.x_bounds_size;
                                }
                            }
                            SelectAxis3D::Y => {
                                if (speed.y * objects_distances.y_dist) < 0. {
                                    speed.y = -speed.y;
                                }
                                if objects_distances.y_bounds_dist < 0. {
                                    object.translation.y =
                                        obstacle.translation.y + objects_distances.y_bounds_size;
                                }
                            }
                            SelectAxis3D::Z => {
                                if (speed.z * objects_distances.z_dist) < 0. {
                                    speed.z = -speed.z;
                                }
                                if objects_distances.z_bounds_dist < 0. {
                                    object.translation.z =
                                        obstacle.translation.z + objects_distances.z_bounds_size;
                                }
                            }
                        }
                        // Add a portion of the obstacle speed to the object
                        // TODO: make this dependent on a bounciness parameter
                        speed.x += obstacle_speed.x / 2.;
                        speed.y += obstacle_speed.y / 2.;
                        speed.z += obstacle_speed.z / 2.;
                    }
                }
            }
        }
    }
}

fn camera_follow(
    time: Res<Time>,
    mut timer: ResMut<PhysicsTimer>,
    mut camera_query: Query<(&mut Speed, &mut Transform, &Player), With<Camera3d>>,
    player_obj_query: Query<
        (&Speed, &Transform, &Player),
        (With<PlayerControl>, Without<Camera3d>),
    >,
) {
    if timer.0.tick(time.delta()).just_finished() {
        for (mut cam_speed, mut cam_transform, cam_player_id) in &mut camera_query {
            for (player_obj_speed, player_obj_transform, player_obj_id) in player_obj_query {
                // Adjust each camera position and orientation
                // to follow the corresponding player object
                if cam_player_id.0 == player_obj_id.0 {
                    cam_speed.x =
                        player_obj_speed.x * (1. + 0.1 * player_obj_transform.translation.x.abs());
                    cam_speed.y =
                        player_obj_speed.y * (1. + 0.1 * player_obj_transform.translation.y.abs());
                    cam_speed.z =
                        player_obj_speed.z * (1. + 0.1 * player_obj_transform.translation.z.abs());
                    cam_transform.look_at(player_obj_transform.translation, Vec3::Y);
                }
            }
        }
    }
}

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
