use std::sync::Mutex;

use bevy::prelude::*;
use bevy::{
    diagnostic::FrameTimeDiagnosticsPlugin, log::LogPlugin,
    render::pipelined_rendering::PipelinedRenderingPlugin, render::RenderPlugin,
};
use bevy_atmosphere::plugin::AtmospherePlugin;
use bevy_ratatui::{error::ErrorPlugin, RatatuiPlugins};
use bevy_ratatui_camera::RatatuiCameraPlugin;

#[cfg(target_os = "linux")]
mod alsa_out;
mod assets;
mod bubbles;
mod camera;
mod cells;
mod creatures;
mod draw;
mod general;
mod input;
mod log;
mod pellets;
pub mod renderer;
mod sound;
mod tank;
pub mod terminal;

pub struct AppPlugin {
    // taken once, when the plugin is built
    creation: Mutex<Option<bevy::render::settings::RenderCreation>>,
    software: bool,
    muted: bool,
}

impl AppPlugin {
    pub fn new(renderer: renderer::Renderer, muted: bool) -> Self {
        Self {
            creation: Mutex::new(Some(renderer.creation)),
            software: renderer.software,
            muted,
        }
    }
}

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        let creation = self.creation.lock().ok().and_then(|mut slot| slot.take());
        app.insert_resource(renderer::Software(self.software))
            .insert_resource(sound::Sound::start())
            .insert_resource(Flags {
                muted: self.muted,
                ..default()
            });
        app.add_plugins((
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: bevy::window::ExitCondition::DontExit,
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: creation.unwrap_or_default(),
                    ..default()
                })
                // one picture at a time, so that the loop knows what it costs
                .disable::<PipelinedRenderingPlugin>()
                .disable::<LogPlugin>(),
            FrameTimeDiagnosticsPlugin {
                smoothing_factor: 1.0,
                ..default()
            },
            RatatuiPlugins {
                enable_mouse_capture: true,
                ..default()
            }
            .build()
            // terminal.rs has its own, which prints one line
            .disable::<ErrorPlugin>(),
            RatatuiCameraPlugin,
            AtmospherePlugin,
        ));

        app.add_plugins((
            assets::plugin,
            bubbles::plugin,
            camera::plugin,
            draw::plugin,
            creatures::plugin,
            general::plugin,
            input::plugin,
            pellets::plugin,
            tank::plugin,
        ));
    }
}

#[derive(Resource, Default)]
pub struct Flags {
    debug: bool,
    muted: bool,
}
