use patchbay_audio::device_is_current;
use patchbay_display as display;
use patchbay_types::{Control, Controls, Device, Direction, display::Display};

pub fn set_volume(device: &Device, value: f32) -> Result<(), String> {
    patchbay_audio::set_volume(device, value, || {
        let display = monitor_for_audio(device)?;
        display::set_volume(&display, value)?;
        sync_output_mute(device, &display, value)
    })
}

fn sync_output_mute(device: &Device, display: &Display, value: f32) -> Result<(), String> {
    let target = value == 0.0;
    match patchbay_audio::native_controls(device).muted {
        Control::Known(current) => {
            if current != target {
                patchbay_audio::set_muted(device, target, || Ok(()))?;
            }
            Ok(())
        }
        _ => display::sync_mute(display, target),
    }
}

pub fn set_muted(device: &Device, muted: bool) -> Result<(), String> {
    patchbay_audio::set_muted(device, muted, || {
        display::set_muted(&monitor_for_audio(device)?, muted)
    })
}

pub fn external_controls(device: &Device) -> Option<Controls> {
    if device.direction != Direction::Output || !device_is_current(device) {
        return None;
    }
    let display = monitor_for_audio(device).ok()?;
    let volume = display::volume(&display);
    let muted = display::muted(&display);
    (volume.is_available() || muted.is_available()).then_some(Controls { volume, muted })
}

pub fn monitor_for_audio(device: &Device) -> Result<Display, String> {
    display::display_for_audio(&device.name)
        .ok_or_else(|| format!("Could not resolve {} to a controllable display", device.name))
}
