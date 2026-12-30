use std::time::Duration;

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy_ratatui::RatatuiContext;
use bevy_ratatui_camera::{RatatuiCamera, RatatuiCameraWidget};
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Stylize},
    text::Text,
};

use crate::{
    cells::{CellPainter, ColorMode},
    renderer::Software,
    Flags,
};

/// How long the line of keys is shown.
const HELP_TIME: Duration = Duration::from_secs(8);
/// The line of keys, the longest that fits.
const HELP: [&str; 3] = [
    " click or f: feed   space: day or night   m: mute   h: help   q: quit ",
    " f: feed  space: light  m: mute  q: quit ",
    " f: feed  q: quit ",
];

pub(super) fn plugin(app: &mut App) {
    app.insert_resource(Painter(CellPainter::new(ColorMode::detect(|name| {
        std::env::var(name).ok()
    }))))
    .insert_resource(Help(Timer::new(HELP_TIME, TimerMode::Once)))
    .add_systems(PostUpdate, draw_scene_system);
}

#[derive(Resource)]
struct Painter(CellPainter);

/// Counts down while the line of keys is shown.
#[derive(Resource)]
pub struct Help(Timer);

impl Help {
    pub fn toggle(&mut self) {
        if self.0.finished() {
            self.0.reset();
        } else {
            self.0.tick(HELP_TIME);
        }
    }
}

/// Size of the picture for a terminal of this size, in pixels: two for every
/// block across and four down, a quarter of that for a software renderer.
fn picture_size(area: Rect, software: bool) -> UVec2 {
    let fine = if software { 1 } else { 2 };
    UVec2::new(
        u32::from(area.width.max(1)) * 2 * fine,
        u32::from(area.height.max(1)) * 4 * fine,
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_scene_system(
    mut ratatui: ResMut<RatatuiContext>,
    mut painter: ResMut<Painter>,
    mut help: ResMut<Help>,
    camera: Single<(&mut RatatuiCamera, &RatatuiCameraWidget)>,
    flags: Res<Flags>,
    software: Res<Software>,
    time: Res<Time<Real>>,
    diagnostics: Res<DiagnosticsStore>,
) -> Result {
    let (mut camera, widget) = camera.into_inner();
    // the time for reading starts with the picture, which can take a while
    if !painter.0.is_empty() {
        help.0.tick(time.delta());
    }

    ratatui.draw(|frame| {
        let area = frame.area();
        let size = picture_size(area, **software);
        if camera.dimensions != size {
            // the next pictures have the new size; this one is stretched
            camera.dimensions = size;
        }
        if let Some(image) = widget.camera_image.as_rgba8() {
            // until all is loaded the picture is empty
            if image
                .pixels()
                .step_by(97)
                .any(|pixel| pixel.0[..3] != [0; 3])
            {
                painter.0.update(image, image.dimensions(), area);
            }
        }
        if painter.0.is_empty() {
            let line = Rect::new(0, area.height / 2, area.width, area.height.min(1));
            let text = Text::raw("Filling the tank ...").alignment(Alignment::Center);
            frame.render_widget(text, line);
        }
        painter.0.render(frame.buffer_mut());

        if flags.debug {
            if let Some(value) = diagnostics
                .get(&FrameTimeDiagnosticsPlugin::FPS)
                .and_then(|fps| fps.smoothed())
            {
                let shift = 11 + if flags.muted { 8 } else { 0 };
                let fps = Text::raw(format!(" fps: {value:.0} "))
                    .alignment(Alignment::Center)
                    .bg(Color::Black)
                    .fg(Color::White);
                frame.render_widget(fps, label_position(area, shift, 9));
            }
        }

        if flags.muted {
            let muted = Text::raw(" muted ")
                .alignment(Alignment::Center)
                .bg(Color::White)
                .fg(Color::Black);
            frame.render_widget(muted, label_position(area, 9, 7));
        }

        if !help.0.finished() {
            if let Some(keys) = HELP.iter().find(|keys| keys.len() <= area.width as usize) {
                let width = keys.len() as u16;
                let line = Rect::new((area.width - width) / 2, area.height - 1, width, 1);
                frame.render_widget(Text::raw(*keys).bg(Color::Black).fg(Color::White), line);
            }
        }
    })?;

    Ok(())
}

/// A place at the top right of the tank, inside the window.
fn label_position(area: Rect, shift: u16, width: u16) -> Rect {
    let tank = area.width.min(area.height * 2);
    let x = (area.width / 2 + tank / 2).saturating_sub(shift);
    let y = 1 + (area.height * 2).saturating_sub(area.width) / 4;
    Rect::new(x, y, width, 1).intersection(area)
}
