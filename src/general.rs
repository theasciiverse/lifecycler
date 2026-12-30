use bevy::prelude::*;

/// Frames per second upstream runs at. A few drifts are steps per frame; they
/// are multiplied with the time a frame took and this, so that they look the
/// same at any frame rate.
pub const UPSTREAM_FPS: f32 = 90.;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, deferred_despawn_system);
}

#[derive(Component)]
pub struct AttemptDespawn;

fn deferred_despawn_system(
    mut commands: Commands,
    to_despawn_query: Query<Entity, With<AttemptDespawn>>,
) {
    for to_despawn in to_despawn_query.iter() {
        if let Ok(mut entity) = commands.get_entity(to_despawn) {
            entity.despawn();
        }
    }
}
