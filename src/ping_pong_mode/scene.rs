use crate::components::*;
use crate::config::{PLAYER1_CAMERA_POS, PLAYER1_START_POS, PLAYER2_CAMERA_POS, PLAYER2_START_POS};
use bevy::prelude::*;
use bevy::{light::PointLight, pbr::StandardMaterial};
use bevy_ggrs::AddRollbackCommandExtension;
use bevy_ggrs::LocalPlayers;

pub fn setup_ping_pong_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    local_players: Res<LocalPlayers>,
) {
    info!("Started rendering scene");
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
        info!("Done rendering scene");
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
