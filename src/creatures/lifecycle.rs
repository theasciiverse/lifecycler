use std::{f32::consts::PI, time::Duration};

use bevy::{prelude::*, time::common_conditions::on_real_timer};
use rand::RngCore;

use crate::{log, pellets::Pellet, Flags};

use super::{
    behavior::CreatureRng,
    fish_behavior::{
        FISH_AGING_INTERVAL_SECONDS, FISH_AVERAGE_LONGEVITY, FISH_BULK_MAX, FISH_SATIATION_MAX,
    },
    fish_systems::FishSpawnEvent,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, setup_lifecycle_system)
        .add_systems(
            Update,
            (
                age_the_living_system,
                fish_skeleton_system,
                snapshot_system.run_if(log::enabled.and(on_real_timer(Duration::from_secs(1)))),
            ),
        );
}

#[derive(Component)]
pub struct FishMortality {
    next_age_timer: Timer,
    age: u32,
    pub(super) satiation: u32,
    bulk: u32,
    longevity: u32,
}

impl FishMortality {
    pub fn new(rng: &mut CreatureRng) -> Self {
        Self {
            next_age_timer: Timer::from_seconds(FISH_AGING_INTERVAL_SECONDS, TimerMode::Repeating),
            age: 0,
            satiation: FISH_SATIATION_MAX / 2,
            bulk: 0,
            longevity: FISH_AVERAGE_LONGEVITY + rng.next_u32() % 32 - 16,
        }
    }
}

#[derive(Component)]
pub struct FishSkeleton;

#[derive(Resource, Deref)]
pub struct FishSkeletonScene(SceneRoot);

fn setup_lifecycle_system(mut commands: Commands, asset_server: Res<AssetServer>) {
    let fish_skeleton =
        SceneRoot(asset_server.load(
            GltfAssetLabel::Scene(0).from_asset("embedded://lifecycler/../assets/skeleton.glb"),
        ));
    commands.insert_resource(FishSkeletonScene(fish_skeleton));
}

fn age_the_living_system(
    mut commands: Commands,
    time: Res<Time>,
    mut living_query: Query<(Entity, &mut FishMortality, &mut Transform)>,
    fish_skeleton: Res<FishSkeletonScene>,
) {
    for (entity, mut mortality, mut transform) in living_query.iter_mut() {
        mortality.next_age_timer.tick(time.delta());

        if mortality.next_age_timer.finished() {
            mortality.next_age_timer.reset();

            mortality.age += 1;
            mortality.satiation -= 1;

            if mortality.satiation > FISH_SATIATION_MAX / 2 && mortality.bulk < FISH_BULK_MAX {
                mortality.bulk += 1;
            }

            if mortality.satiation == 0 || mortality.age > mortality.longevity {
                log::log(format_args!(
                    "a fish dies, age {} of {}, satiation {}",
                    mortality.age, mortality.longevity, mortality.satiation
                ));
                commands.entity(entity).despawn();
                commands.spawn((
                    FishSkeleton,
                    fish_skeleton.clone(),
                    transform.with_rotation(Quat::from_rotation_x(PI)),
                ));
            }
        }

        transform.scale = Vec3::new(
            0.1 + 0.15 * (mortality.bulk as f32 / FISH_BULK_MAX as f32),
            0.1,
            0.08 + 0.14 * (mortality.bulk as f32 / FISH_BULK_MAX as f32)
                + 0.03 * (mortality.satiation as f32 / FISH_SATIATION_MAX as f32).min(1.),
        );
    }
}

fn fish_skeleton_system(
    time: Res<Time>,
    mut commands: Commands,
    mut skeleton_query: Query<(Entity, &mut Transform), With<FishSkeleton>>,
    mut spawn_events: EventWriter<FishSpawnEvent>,
) {
    for (entity, mut transform) in skeleton_query.iter_mut() {
        transform.translation.y -= time.delta_secs() / 10.;

        if transform.translation.y < -1.9 {
            commands.entity(entity).despawn();
            spawn_events.write(FishSpawnEvent(transform.translation));
        }
    }
}

/// The line a second in the session log.
fn snapshot_system(
    time: Res<Time<Real>>,
    flags: Res<Flags>,
    fishes: Query<&FishMortality>,
    skeletons: Query<(), With<FishSkeleton>>,
    pellets: Query<(), With<Pellet>>,
    mut frames: Local<(u32, f32)>,
    frame: Res<bevy::diagnostic::FrameCount>,
) {
    let seconds = time.elapsed_secs();
    let fps = frame.0.wrapping_sub(frames.0) as f32 / (seconds - frames.1).max(0.001);
    *frames = (frame.0, seconds);
    let state: Vec<_> = fishes
        .iter()
        .map(|fish| (fish.age, fish.satiation, fish.bulk))
        .collect();
    log::log(format_args!(
        "tank: {fps:.0} pictures/s, fish {}, skeletons {}, pellets {}, muted {}, (age, satiation, bulk) {state:?}",
        fishes.iter().len(),
        skeletons.iter().len(),
        pellets.iter().len(),
        flags.muted,
    ));
}
