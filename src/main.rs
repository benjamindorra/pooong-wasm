use bevy::{light::PointLight, pbr::StandardMaterial, prelude::*};

#[derive(Resource)]
struct PhysicsTimer(Timer);

#[derive(Resource)]
struct RulesTimer(Timer);

#[derive(Resource)]
struct CurrentPlayer(u8);

#[derive(Component)]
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

#[derive(Component)]
struct Player(u8);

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

const PHYSICS_DELTA: f32 = 1. / 60.;
const RULES_DELTA: f32 = 1. / 60.;
const GRAVITY_ACCEL: f32 = 9.8;
const COLLISION_MIN_DIST: f32 = 0.5;
const PLAYER1_START_POS: Vec3 = Vec3::new(0., 2., 10.);
const PLAYER2_START_POS: Vec3 = Vec3::new(0., 2., -10.);
const BALL_START_POS_PAIR_ROUND: Vec3 = Vec3::new(0., 2., 7.);
const BALL_START_POS_ODD_ROUND: Vec3 = Vec3::new(0., 2., -7.);
const BALL_START_VEL: Vec3 = Vec3::new(0., 0., 0.);
const PLAYER1_CAMERA_POS: Vec3 = Vec3::new(0., 7., 25.);
const PLAYER2_CAMERA_POS: Vec3 = Vec3::new(0., 7., -25.);

fn main() {
    App::new()
        .insert_resource(PhysicsTimer(Timer::from_seconds(
            PHYSICS_DELTA,
            TimerMode::Repeating,
        )))
        .insert_resource(CurrentPlayer(1))
        .add_plugins(DefaultPlugins)
        .add_plugins(Physics)
        .add_plugins(Rules)
        .add_plugins(UI)
        .add_systems(Startup, setup)
        .add_systems(Update, player_control)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Player1 camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(PLAYER1_CAMERA_POS).looking_at(PLAYER1_START_POS, Vec3::Y),
        Player(1),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
    ));
    // Table Player 1 side
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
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
        Transform::from_xyz(0., 0., -0.5).with_scale(Vec3::new(10., 1., 1.)),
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
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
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
        Player(1),
        ApplyRule(Rule::ChangeActivePlayer),
        NumPoints(0),
    ));
    // Player2 simulacrum
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            ..Default::default()
        })),
        Transform::from_translation(PLAYER2_START_POS).with_scale(Vec3::new(2., 2., 0.5)),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        Collision,
        Player(2),
        PlayerControl,
        ApplyRule(Rule::ChangeActivePlayer),
        NumPoints(0),
    ));
    // Light
    commands.spawn((PointLight { ..default() }, Transform::from_xyz(2., 2., 1.)));
}

fn player_control(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    current_player: Res<CurrentPlayer>,
    mut query: Query<(&mut Speed, &Player), With<PlayerControl>>,
) {
    for (mut speed, player_id) in &mut query {
        if player_id.0 != current_player.0 {
            continue;
        }
        if keyboard_input.pressed(KeyCode::KeyA) {
            speed.x = -10.;
        }

        if keyboard_input.pressed(KeyCode::KeyD) {
            speed.x = 10.;
        }

        if keyboard_input.pressed(KeyCode::KeyW) {
            speed.z = -10.;
        }

        if keyboard_input.pressed(KeyCode::KeyS) {
            speed.z = 10.;
        }

        if keyboard_input.pressed(KeyCode::Space) {
            speed.y = 10.;
        }

        if keyboard_input.pressed(KeyCode::ControlLeft) {
            speed.y = -10.;
        }

        if keyboard_input.any_just_released([
            KeyCode::KeyD,
            KeyCode::KeyA,
            KeyCode::KeyW,
            KeyCode::KeyS,
            KeyCode::Space,
            KeyCode::ControlLeft,
        ]) {
            speed.x = 0.;
            speed.z = 0.;
            speed.y = 0.;
        }
    }
}

pub struct Physics;

impl Plugin for Physics {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, gravity);
        app.add_systems(Update, bounce);
        app.add_systems(Update, (apply_speed, camera_follow).chain());
    }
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
) {
    if timer.0.tick(time.delta()).just_finished() {
        for (mut speed, mut object, object_id) in &mut dynamic_query {
            for (obstacle_speed, obstacle, obstacle_id) in &obstacle_query {
                if object_id != obstacle_id {
                    let (are_colliding, objects_distances) =
                        check_collision(&object, &obstacle, COLLISION_MIN_DIST, true);
                    let objects_distances = objects_distances.unwrap();
                    if are_colliding {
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
                        speed.x += obstacle_speed.x;
                        speed.y += obstacle_speed.y;
                        speed.z += obstacle_speed.z;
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
        app.add_systems(Startup, init_scores);
        app.add_systems(
            Update,
            (collision_rules, modify_points, round_ender, round_starter).chain(),
        );
        app.world_mut().write_message(RoundEnd);
        //app.add_systems(Update, round_starter.run(On<RoundEndEvent>));
        //app.add_observer(|_: On<RoundEndEvent>, app: &mut App| {
        //    app.add_systems(Startup, round_starter); //_if(once_after_delay(Duration::from_secs(3)));
        //});
    }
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
                            // Switch player between 1 and 2
                            active_player.0 = (active_player.0 + 1) % 2 + 1;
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
    mut players_query: Query<(&Player, &mut NumPoints)>,
) {
    // Initialize winner as None
    let mut winner: Option<u8> = None;
    if timer.0.tick(time.delta()).just_finished() {
        for (num_bounces, active_player, mut end_round) in &mut ball_query {
            if num_bounces.ground >= 1 {
                if active_player.0 == 1 {
                    if num_bounces.player1 == 1 && num_bounces.player2 >= 1 {
                        winner = Some(1);
                    } else {
                        winner = Some(2);
                    }
                }
                if active_player.0 == 2 {
                    if num_bounces.player2 == 1 && num_bounces.player1 >= 1 {
                        winner = Some(2);
                    } else {
                        winner = Some(1);
                    }
                }
            }
            if num_bounces.player1 >= 2 {
                if active_player.0 == 2 && num_bounces.player2 == 1 {
                    winner = Some(2);
                } else {
                    winner = Some(1);
                }
            }
            if num_bounces.player2 >= 2 {
                if active_player.0 == 1 && num_bounces.player1 == 1 {
                    winner = Some(1);
                } else {
                    winner = Some(2);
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
                for (player, mut num_points) in players_query {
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
    mut message: MessageWriter<RoundEnd>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        for (entity, end_round) in ball_query {
            if end_round.0 {
                commands.entity(entity).despawn();
                message.write(RoundEnd);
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
    mut message: MessageReader<RoundEnd>,
) {
    let mut total_score: u8 = 0;
    for _ in message.read() {
        // Get the score to place the ball
        // Reset the rackets and cameras positions
        for (mut camera, camera_id) in &mut cameras_query {
            for (mut player, player_id, num_points) in &mut players_query {
                total_score += num_points.0;
                if player_id.0 == camera_id.0 {
                    match camera_id.0 {
                        1 => {
                            player.translation = PLAYER1_START_POS;
                            camera.translation = PLAYER1_CAMERA_POS;
                            camera.look_at(PLAYER1_CAMERA_POS, Vec3::Y);
                        }
                        2 => {
                            player.translation = PLAYER2_START_POS;
                            camera.translation = PLAYER2_CAMERA_POS;
                            camera.look_at(PLAYER2_CAMERA_POS, Vec3::Y);
                        }
                        _ => {}
                    }
                }
            }
        }
        println!("{total_score}");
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
            Fall,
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
        app.add_systems(Startup, ui_setup);
        app.add_systems(Update, update_scores);
    }
}

fn ui_setup(mut commands: Commands, assets: Res<AssetServer>) {
    //commands.spawn(Camera2d);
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
                1 => player1_score = num_points.0.clone(),
                2 => player2_score = num_points.0.clone(),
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
