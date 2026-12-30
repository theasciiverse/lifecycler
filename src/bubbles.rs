use bevy::prelude::*;

const BUBBLE_INTERVAL_SECONDS: f32 = 5.;
const BUBBLE_LIFETIME_SECONDS: f32 = 3.;
const BUBBLE_SPEED: f32 = 0.2;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, bubbles_setup_system)
        .add_systems(Update, (spawn_bubbles_system, move_bubbles_system));
}

/// Counts the seconds to the next bubble.
#[derive(Resource)]
struct Bubbler {
    timer: Timer,
    mesh: Handle<Mesh>,
}

#[derive(Component)]
struct Bubble {
    age: f32,
}

fn bubbles_setup_system(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(Bubbler {
        timer: Timer::from_seconds(BUBBLE_INTERVAL_SECONDS, TimerMode::Repeating),
        mesh: meshes.add(Rectangle::new(1., 1.)),
    });
}

fn spawn_bubbles_system(
    mut commands: Commands,
    time: Res<Time>,
    mut bubbler: ResMut<Bubbler>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !bubbler.timer.tick(time.delta()).just_finished() {
        return;
    }
    commands.spawn((
        Bubble { age: 0. },
        Mesh3d(bubbler.mesh.clone()),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        Transform::from_xyz(1.7 * time.elapsed_secs().sin(), -1.7, 0.15)
            .with_scale(Vec3::splat(0.05)),
    ));
}

/// Bubbles rise, and near the end of their life they shrink and fade.
fn move_bubbles_system(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bubbles: Query<(
        Entity,
        &mut Bubble,
        &mut Transform,
        &MeshMaterial3d<StandardMaterial>,
    )>,
) {
    for (entity, mut bubble, mut transform, material) in &mut bubbles {
        bubble.age += time.delta_secs();
        let life = bubble.age / BUBBLE_LIFETIME_SECONDS;
        if life >= 1. {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation.y += BUBBLE_SPEED * time.delta_secs();
        transform.scale = Vec3::splat(0.05 - 0.03 * ((life - 0.3) / 0.7).max(0.));
        if let Some(material) = materials.get_mut(material) {
            let white = 0.9 - 0.1 * (life / 0.7).min(1.);
            let alpha = if life < 0.7 {
                0.8 - 0.1 * life / 0.7
            } else {
                0.7 * (1. - life) / 0.3
            };
            material.base_color = Color::linear_rgba(white, white, 1., alpha);
        }
    }
}
