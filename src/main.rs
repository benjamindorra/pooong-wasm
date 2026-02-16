use bevy::{light::PointLight, math::bounding::Aabb3d, pbr::StandardMaterial, prelude::*};

#[derive(Resource)]
struct PhysicsTimer(Timer);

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

enum SelectAxis3D {
    X,
    Y,
    Z,
}

const PHYSICS_DELTA: f32 = 1. / 60.;
const GRAVITY_ACCEL: f32 = 9.8;

fn main() {
    App::new()
        .insert_resource(PhysicsTimer(Timer::from_seconds(
            PHYSICS_DELTA,
            TimerMode::Repeating,
        )))
        .add_plugins(DefaultPlugins)
        .add_plugins(Physics)
        .add_systems(Startup, setup)
        .add_systems(Update, player_control)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0., 3., 12.).looking_at(Vec3::new(0., 0., 5.), Vec3::Y),
        Player(0),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
    ));
    commands.spawn((
        Mesh3d(meshes.add(Capsule3d::new(0.5, 0.))),
        MeshMaterial3d(materials.add(StandardMaterial {
            ..Default::default()
        })),
        Transform::from_xyz(0., 2., 0.).with_scale(Vec3::new(0.5, 0.5, 0.5)),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        Fall,
        Dynamic,
        Collision,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            ..Default::default()
        })),
        Transform::from_xyz(0., -1., 0.).with_scale(Vec3::new(10., 1., 20.)),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        Collision,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            ..Default::default()
        })),
        Transform::from_xyz(0., 0., -5.).with_scale(Vec3::new(5., 10., 1.)),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        Collision,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            ..Default::default()
        })),
        Transform::from_xyz(0., 0., 5.).with_scale(Vec3::new(1., 2., 1.)),
        Speed {
            x: 0.,
            y: 0.,
            z: 0.,
        },
        Collision,
        PlayerControl,
        Player(0),
    ));
    commands.spawn((PointLight { ..default() }, Transform::from_xyz(2., 2., 1.)));
}

fn player_control(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Speed, With<PlayerControl>>,
) {
    for mut speed in &mut query {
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
                    let x_dist = object.translation.x - obstacle.translation.x;
                    let x_bounds_size = (object.scale.x + obstacle.scale.x) / 2.;
                    let x_bounds_dist = x_dist.abs() - x_bounds_size;
                    let y_dist = object.translation.y - obstacle.translation.y;
                    let y_bounds_size = (object.scale.y + obstacle.scale.y) / 2.;
                    let y_bounds_dist = y_dist.abs() - y_bounds_size;
                    let z_dist = object.translation.z - obstacle.translation.z;
                    let z_bounds_size = (object.scale.z + obstacle.scale.z) / 2.;
                    let z_bounds_dist = z_dist.abs() - z_bounds_size;

                    // Check for collision with the bounding box
                    if x_bounds_dist < 0.5 && y_bounds_dist < 0.5 && z_bounds_dist < 0.5 {
                        match intersecting_axis_3d(x_bounds_dist, y_bounds_dist, z_bounds_dist) {
                            SelectAxis3D::X => {
                                // Check that the moving object speed is directed towards the obstacle
                                // to avoid double trigger
                                if (speed.x * x_dist) < 0. {
                                    speed.x = -speed.x;
                                }
                                // If the distance is negative, set it to 0
                                // Helps avoid collision bugs
                                // TODO: improve so it follows the orientation
                                if x_bounds_dist < 0. {
                                    object.translation.x = obstacle.translation.x + x_bounds_size;
                                }
                            }
                            SelectAxis3D::Y => {
                                if (speed.y * y_dist) < 0. {
                                    speed.y = -speed.y;
                                }
                                if y_bounds_dist < 0. {
                                    object.translation.y = obstacle.translation.y + y_bounds_size;
                                }
                            }
                            SelectAxis3D::Z => {
                                if (speed.z * z_dist) < 0. {
                                    speed.z = -speed.z;
                                }
                                if z_bounds_dist < 0. {
                                    object.translation.z = obstacle.translation.z + z_bounds_size;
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
