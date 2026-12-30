use bevy::prelude::*;
use bevy_ratatui::event::{KeyEvent, MouseEvent};
use bevy_ratatui::RatatuiContext;
use crossterm::event::{KeyCode, KeyEventKind, MouseButton, MouseEventKind};
use rand::Rng;

use crate::{camera::DaylightEvent, draw::Help, log::log, pellets::PelletEvent, Flags};

const DRAGS_PER_EVENT: u32 = 2;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, (handle_keyboard_system, handle_mouse_system))
        .init_resource::<DragThreshold>();
}

#[derive(Resource, Default, Deref, DerefMut)]
pub struct DragThreshold(u32);

fn handle_keyboard_system(
    mut ratatui_events: EventReader<KeyEvent>,
    mut exit: EventWriter<AppExit>,
    mut flags: ResMut<Flags>,
    mut daylight_event: EventWriter<DaylightEvent>,
    mut pellet_event: EventWriter<PelletEvent>,
    mut help: ResMut<Help>,
) {
    for key_event in ratatui_events.read() {
        log(format_args!("input {key_event:?}"));
        match key_event.kind {
            KeyEventKind::Press | KeyEventKind::Repeat => match key_event.code {
                KeyCode::Char('q' | 'Q') | KeyCode::Esc => {
                    exit.write_default();
                }

                KeyCode::Char('d' | 'D') => {
                    flags.debug = !flags.debug;
                }

                KeyCode::Char('m' | 'M') => {
                    flags.muted = !flags.muted;
                }

                KeyCode::Char(' ') => {
                    daylight_event.write_default();
                }

                // food without a mouse: a pellet somewhere near the top
                KeyCode::Char('f' | 'F') => {
                    let x = rand::thread_rng().gen_range(-1.5..1.5);
                    pellet_event.write(PelletEvent(Transform::from_xyz(x, 1.5, 0.)));
                }

                KeyCode::Char('h' | 'H' | '?') => help.toggle(),

                _ => {}
            },
            _ => {}
        }
    }
}

fn handle_mouse_system(
    mut events: EventReader<MouseEvent>,
    mut pellet_event: EventWriter<PelletEvent>,
    mut drag_threshold: ResMut<DragThreshold>,
    ratatui: Res<RatatuiContext>,
    camera: Single<(&Camera, &GlobalTransform)>,
) {
    for event in events.read() {
        let (camera, camera_transform) = *camera;

        match event.kind {
            MouseEventKind::Drag(MouseButton::Left) | MouseEventKind::Down(MouseButton::Left) => {
                if **drag_threshold == 0 || event.kind == MouseEventKind::Down(MouseButton::Left) {
                    **drag_threshold = DRAGS_PER_EVENT;

                    let Ok(size) = ratatui.size() else {
                        continue;
                    };
                    let ndc = cell_to_ndc(event.column, event.row, size.width, size.height);

                    // from the camera through the cell to the middle of the tank
                    let eye = camera_transform.translation();
                    let Some(ray) = camera
                        .ndc_to_world(camera_transform, ndc.extend(0.5))
                        .and_then(|point| Dir3::new(point - eye).ok())
                        .map(|direction| Ray3d::new(eye, direction))
                    else {
                        continue;
                    };
                    let Some(intersect_distance) =
                        ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Z))
                    else {
                        continue;
                    };

                    let intersect = ray.get_point(intersect_distance);
                    log(format_args!(
                        "click {} {} at {intersect}",
                        event.column, event.row
                    ));

                    if !(-1.9..1.9).contains(&intersect.x) {
                        continue;
                    }

                    let world_transform = Transform::from_translation(intersect);

                    pellet_event.write(PelletEvent(world_transform));
                } else {
                    **drag_threshold -= 1;
                }
            }
            _ => {}
        }
    }
}

/// The middle of a terminal cell, from -1 to 1 to the right and up.
fn cell_to_ndc(column: u16, row: u16, width: u16, height: u16) -> Vec2 {
    let part = |at: u16, of: u16| (f32::from(at) + 0.5) / f32::from(of.max(1)) * 2. - 1.;
    Vec2::new(part(column, width), -part(row, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_are_seen_from_the_middle_of_the_picture() {
        assert_eq!(cell_to_ndc(0, 0, 1, 1), Vec2::ZERO);
        assert_eq!(cell_to_ndc(0, 0, 2, 2), Vec2::new(-0.5, 0.5));
        assert_eq!(cell_to_ndc(99, 29, 100, 30).round(), Vec2::new(1., -1.));
        // a mouse can report a cell while the window shrinks to nothing
        assert!(cell_to_ndc(5, 5, 0, 0).is_finite());
    }
}
