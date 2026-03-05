use crate::components::*;
use crate::config::*;
use crate::ipc::*;
use crate::ping_pong_mode::controls::player_movement;
use bevy::prelude::*;
use bevy_ggrs::*;

#[derive(Resource, Clone)]
struct PhysicsTimer(Timer);

enum SelectAxis3D {
    X,
    Y,
    Z,
}

pub struct Physics;

impl Plugin for Physics {
    fn build(&self, app: &mut App) {
        app.insert_resource(PhysicsTimer(Timer::from_seconds(
            PHYSICS_DELTA,
            TimerMode::Repeating,
        )));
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

pub struct ObjectsDistances {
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

pub fn check_collision(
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
