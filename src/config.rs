use bevy::prelude::*;
use bevy_ggrs;
use bevy_matchbox::prelude::*;

pub const PHYSICS_DELTA: f32 = 1. / 60.;
pub const RULES_DELTA: f32 = 1. / 60.;
pub const GRAVITY_ACCEL: f32 = 9.8;
pub const COLLISION_MIN_DIST: f32 = 0.5;
pub const PLAYER1_START_POS: Vec3 = Vec3::new(0., 2., 10.);
pub const PLAYER2_START_POS: Vec3 = Vec3::new(0., 2., -10.);
pub const BALL_START_POS_PAIR_ROUND: Vec3 = Vec3::new(0., 2., 7.);
pub const BALL_START_POS_ODD_ROUND: Vec3 = Vec3::new(0., 2., -7.);
pub const BALL_START_VEL: Vec3 = Vec3::new(0., 0., 0.);
pub const PLAYER1_CAMERA_POS: Vec3 = Vec3::new(-3., 9., 25.);
pub const PLAYER2_CAMERA_POS: Vec3 = Vec3::new(3., 9., -25.);

// The first generic parameter, u8, is the input type: 4-directions + fire fits
// easily in a single byte
// The second parameter is the address type of peers: Matchbox' WebRtcSocket
// addresses are called `PeerId`s
pub type Config = bevy_ggrs::GgrsConfig<u8, PeerId>;

pub const INPUT_UP: u8 = 1 << 0;
pub const INPUT_DOWN: u8 = 1 << 1;
pub const INPUT_LEFT: u8 = 1 << 2;
pub const INPUT_RIGHT: u8 = 1 << 3;
pub const INPUT_FORWARD: u8 = 1 << 4;
pub const INPUT_BACKWARD: u8 = 1 << 5;
