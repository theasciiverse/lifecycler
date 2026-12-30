//! Finds something to draw with before the aquarium starts: a graphics card, or
//! a software renderer such as Mesa's, which works without a card, a display or
//! over SSH.

use std::sync::Arc;

use bevy::prelude::*;
use bevy::render::{
    renderer::{initialize_renderer, RenderInstance, WgpuWrapper},
    settings::{RenderCreation, WgpuSettings},
};
use bevy::tasks::block_on;
use wgpu::{Backends, DeviceType, PowerPreference, RequestAdapterOptions};

use crate::log::log;

pub const NO_RENDERER: &str = if cfg!(target_os = "linux") {
    "Lifecycler found nothing to draw with: it needs a graphics card with a Vulkan driver, or Mesa's software renderer (package mesa-vulkan-drivers or vulkan-swrast)."
} else {
    "Lifecycler found nothing to draw with: it needs a graphics card with a current driver."
};

/// True when the processor draws, not a graphics card.
#[derive(Resource, Deref, Clone, Copy)]
pub struct Software(pub bool);

pub struct Renderer {
    pub creation: RenderCreation,
    pub software: bool,
}

/// `LIFECYCLER_RENDERER=software` takes the software renderer although there is
/// a card, and `none` takes nothing, to see what happens then.
///
/// OpenGL is left out: one of Bevy's shaders doesn't work with it, and machines
/// that have only that nearly always have a software Vulkan too.
pub fn find() -> Option<Renderer> {
    let wish = std::env::var("LIFECYCLER_RENDERER").unwrap_or_default();
    if wish == "none" {
        return None;
    }
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: Backends::VULKAN | Backends::METAL | Backends::DX12,
        ..default()
    });
    let options = RequestAdapterOptions {
        power_preference: PowerPreference::LowPower,
        force_fallback_adapter: wish == "software",
        compatible_surface: None,
    };
    let info = block_on(instance.request_adapter(&options))?.get_info();
    let software = info.device_type == DeviceType::Cpu;
    if software && cfg!(all(windows, target_arch = "aarch64")) {
        // Windows' own software renderer on ARM overflows its stack after a
        // picture or two and takes the program with it.
        log(format_args!("left alone, it crashes: {info:?}"));
        return None;
    }
    log(format_args!("drawing with {info:?}"));
    let (device, queue, info, adapter) = block_on(initialize_renderer(
        &instance,
        &WgpuSettings::default(),
        &options,
    ));
    Some(Renderer {
        software,
        creation: RenderCreation::manual(
            device,
            queue,
            info,
            adapter,
            RenderInstance(Arc::new(WgpuWrapper::new(instance))),
        ),
    })
}
