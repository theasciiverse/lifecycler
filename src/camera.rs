use std::f32::consts::FRAC_PI_4;

use bevy::{core_pipeline::bloom::Bloom, pbr::PointLightShadowMap, prelude::*};
use bevy_atmosphere::plugin::AtmosphereCamera;
use bevy_ratatui_camera::RatatuiCamera;

use crate::{
    renderer::Software,
    sound::{Sfx, Sound},
    Flags,
};

const LIGHT_INTENSITY_DAYTIME: f32 = 500_000.;
const LIGHT_INTENSITY_NIGHTTIME: f32 = 500_000.;

const LIGHT_COLOR_DAYTIME: Color = Color::hsl(190., 0.5, 1.0);
const LIGHT_COLOR_NIGHTTIME: Color = Color::hsl(36., 0.2, 0.5);

const LIGHT_TRANSLATION_DAYTIME: Vec3 = Vec3::new(1.7, 2.5, 5.);
const LIGHT_TRANSLATION_NIGHTTIME: Vec3 = Vec3::new(0., -2.5, 5.);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, setup_camera_system)
        .add_systems(Update, (toggle_daylight_system, fit_tank_system))
        .add_event::<DaylightEvent>();
}

#[derive(Component)]
pub struct Daylight;

#[derive(Event, Default)]
pub struct DaylightEvent;

fn setup_camera_system(mut commands: Commands, software: Res<Software>) {
    // shadows are most of the work for a processor: smaller ones there
    if **software {
        commands.insert_resource(PointLightShadowMap { size: 256 });
    }

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0., 0., 5.).looking_at(Vec3::ZERO, Vec3::Y),
        // draw.rs sets the size of the picture
        RatatuiCamera::new(1, 1),
        Bloom::OLD_SCHOOL,
        AtmosphereCamera::default(),
        Msaa::Off,
    ));

    commands.spawn((
        Daylight,
        PointLight {
            intensity: LIGHT_INTENSITY_DAYTIME,
            color: LIGHT_COLOR_DAYTIME,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_translation(LIGHT_TRANSLATION_DAYTIME),
    ));
}

fn toggle_daylight_system(
    mut commands: Commands,
    camera: Single<(Entity, Option<&AtmosphereCamera>), With<Camera>>,
    mut light: Single<(&mut PointLight, &mut Transform), With<Daylight>>,
    mut daylight_events: EventReader<DaylightEvent>,
    flags: Res<Flags>,
    sound: Res<Sound>,
) {
    for _ in daylight_events.read() {
        let (ref camera_entity, ref atmosphere) = *camera;
        let (ref mut light, ref mut light_transform) = *light;

        if atmosphere.is_some() {
            sound.play(Sfx::Off, &flags);
            commands.entity(*camera_entity).remove::<AtmosphereCamera>();
            light.intensity = LIGHT_INTENSITY_NIGHTTIME;
            light.color = LIGHT_COLOR_NIGHTTIME;
            light_transform.translation = LIGHT_TRANSLATION_NIGHTTIME;
        } else {
            sound.play(Sfx::On, &flags);
            commands
                .entity(*camera_entity)
                .insert(AtmosphereCamera::default());
            light.intensity = LIGHT_INTENSITY_DAYTIME;
            light.color = LIGHT_COLOR_DAYTIME;
            light_transform.translation = LIGHT_TRANSLATION_DAYTIME;
        }
    }
}

/// Upstream shows the tank at the full height of the window. In a window less
/// wide than the tank the view opens up until its sides fit.
fn fit_tank_system(mut projection: Single<(&Camera, &mut Projection)>) {
    const TANK_ASPECT: f32 = 1.12;
    let (camera, projection) = &mut *projection;
    let Some(size) = camera.logical_target_size() else {
        return;
    };
    let Projection::Perspective(perspective) = projection.bypass_change_detection() else {
        return;
    };
    let widen = (TANK_ASPECT * size.y / size.x.max(1.)).clamp(1., 8.);
    let fov = 2. * ((FRAC_PI_4 / 2.).tan() * widen).atan();
    if (perspective.fov - fov).abs() > 1e-3 {
        perspective.fov = fov;
        projection.set_changed();
    }
}
