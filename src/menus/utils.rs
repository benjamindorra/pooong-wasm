use bevy::prelude::*;

pub(super) fn spawn_camera2d(mut commands: Commands) {
    commands.spawn(Camera2d::default());
}

pub(super) fn clear_menu(
    entities: Query<Entity, Or<(With<Button>, With<Camera>)>>,
    mut commands: Commands,
) {
    for e in entities {
        commands.entity(e).despawn();
    }
}
