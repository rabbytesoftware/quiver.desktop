use windows::core::BOOL;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    USER_DEFAULT_SCREEN_DPI, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW,
};

use crate::placement::{Edges, Frame, Space};
use crate::{Error, Result};

pub fn space_of(
    display: u32,
    _: Frame,
) -> Result<Space> {
    let monitor = monitors()?.into_iter().nth(display as usize);
    let monitor = monitor.ok_or_else(|| failed("the screen is gone"))?;
    let dpi = dpi_of(monitor)?;
    let scale = f64::from(dpi) / f64::from(USER_DEFAULT_SCREEN_DPI);
    Ok(Space {
        work_area: Some(frame_of(work_area_of(monitor)?, scale)),
        around: half_on_each_side(window_around_nothing(dpi)?, scale),
    })
}

fn failed(error: impl std::fmt::Display) -> Error {
    Error::WindowPlace(error.to_string())
}

fn monitors() -> Result<Vec<HMONITOR>> {
    let mut monitors: Vec<HMONITOR> = Vec::new();
    let found = LPARAM(&raw mut monitors as isize);
    unsafe { EnumDisplayMonitors(None, None, Some(note), found) }
        .ok()
        .map_err(failed)?;
    Ok(monitors)
}

unsafe extern "system" fn note(
    monitor: HMONITOR,
    _: HDC,
    _: *mut RECT,
    found: LPARAM,
) -> BOOL {
    let monitors = found.0 as *mut Vec<HMONITOR>;
    unsafe { (*monitors).push(monitor) };
    true.into()
}

fn dpi_of(monitor: HMONITOR) -> Result<u32> {
    let (mut across, mut down) = (0, 0);
    unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut across, &mut down) }
        .map_err(failed)?;
    Ok(across)
}

fn work_area_of(monitor: HMONITOR) -> Result<RECT> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..MONITORINFO::default()
    };
    unsafe { GetMonitorInfoW(monitor, &mut info) }
        .ok()
        .map_err(failed)?;
    Ok(info.rcWork)
}

fn window_around_nothing(dpi: u32) -> Result<RECT> {
    let mut around = RECT::default();
    let (style, more) = (WS_OVERLAPPEDWINDOW, WINDOW_EX_STYLE::default());
    unsafe { AdjustWindowRectExForDpi(&mut around, style, false, more, dpi) }.map_err(failed)?;
    Ok(around)
}

fn frame_of(
    rect: RECT,
    scale: f64,
) -> Frame {
    Frame {
        x: f64::from(rect.left) / scale,
        y: f64::from(rect.top) / scale,
        width: f64::from(rect.right - rect.left) / scale,
        height: f64::from(rect.bottom - rect.top) / scale,
    }
}

fn half_on_each_side(
    around: RECT,
    scale: f64,
) -> Edges {
    let (width, height) = (around.right - around.left, around.bottom - around.top);
    let (left, top) = (width / 2, height / 2);
    let length = |pixels: i32| f64::from(pixels) / scale;
    Edges {
        left: length(left),
        top: length(top),
        right: length(width - left),
        bottom: length(height - top),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bounds_of_a_window_have_half_of_its_frame_on_each_side() {
        let around = RECT {
            left: -8,
            top: -31,
            right: 8,
            bottom: 8,
        };
        let wanted = |scale: f64| Edges {
            left: 8.0 / scale,
            top: 19.0 / scale,
            right: 8.0 / scale,
            bottom: 20.0 / scale,
        };
        for scale in [1.0, 1.5] {
            assert_eq!(half_on_each_side(around, scale), wanted(scale));
        }
    }

    #[test]
    fn the_work_area_lies_in_the_screen_and_a_window_has_a_title_bar() {
        let first = space_of(0, frame_of(RECT::default(), 1.0)).unwrap();
        let area = first.work_area.unwrap();
        assert!(area.is_usable(), "{area:?}");
        assert!(first.around.top > 0.0, "{first:?}");
    }
}
