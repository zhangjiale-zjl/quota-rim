//! Pure placement in physical coordinates. No window or monitor calls here.
use quota_rim_core::{
    config::{DisplayMode, DockSide},
    constants::{MAX_PANEL_HEIGHT, MIN_PANEL_HEIGHT},
};
use tauri::{PhysicalPosition, PhysicalSize};
const HIT: (f64, f64) = (10., 60.);
// Keep the WebView stationary when resizing. Only the visible region changes.
const FULL_SURFACE: (f64, f64) = (348., MAX_PANEL_HEIGHT as f64);
const COMPACT: f64 = 268.;
const MENU_MIN_SIZE: (f64, f64) = (COMPACT, 296.);
const HEADER_FOOTER: f64 = 84.;
const ROW: f64 = 38.;
const MAX_HEIGHT: f64 = 380.;
const HALF: i32 = 2;
const SOURCE_COUNT: usize = quota_rim_core::model::Source::ALL.len();

#[derive(Default, PartialEq, Eq, Debug, Clone, Copy)]
pub enum PanelSurface {
    #[default]
    Collapsed,
    Minimal,
    Full,
    Menu(DisplayMode),
}

impl From<DisplayMode> for PanelSurface {
    fn from(mode: DisplayMode) -> Self {
        match mode {
            DisplayMode::Full => Self::Full,
            DisplayMode::Minimal => Self::Minimal,
        }
    }
}

pub fn surface_dimensions(panel: PanelSurface, count: usize) -> (f64, f64) {
    match panel {
        PanelSurface::Full => FULL_SURFACE,
        PanelSurface::Collapsed => HIT,
        PanelSurface::Menu(mode) => {
            let (width, height) = surface_dimensions(mode.into(), count);
            (width.max(MENU_MIN_SIZE.0), height.max(MENU_MIN_SIZE.1))
        }
        PanelSurface::Minimal => (
            COMPACT,
            (HEADER_FOOTER + count as f64 * ROW).clamp(MIN_PANEL_HEIGHT as f64, MAX_HEIGHT),
        ),
    }
}

pub fn geometry_for(
    origin: PhysicalPosition<i32>,
    area: PhysicalSize<u32>,
    dpi: f64,
    side: DockSide,
    ratio: f64,
    panel: PanelSurface,
    count: usize,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let (w, h) = surface_dimensions(panel, count);
    let scale = |v: f64, cap: u32| ((v * dpi).round() as u32).max(1).min(cap);
    let size = PhysicalSize::new(scale(w, area.width), scale(h, area.height));
    let dx = match side {
        DockSide::Left => 0,
        DockSide::Right => area.width - size.width,
    };
    let dy = (ratio.clamp(0., 1.) * f64::from(area.height - size.height)).round() as u32;
    (
        PhysicalPosition::new(
            origin.x.saturating_add_unsigned(dx),
            origin.y.saturating_add_unsigned(dy),
        ),
        size,
    )
}

/// Collapsed hit target in the fixed panel's local physical coordinates.
pub fn rail_bounds(
    panel: PhysicalSize<u32>,
    scale: f64,
    side: DockSide,
    ratio: f64,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    geometry_for(
        PhysicalPosition::new(0, 0),
        panel,
        scale,
        side,
        ratio,
        PanelSurface::Collapsed,
        0,
    )
}

/// Round outward at fractional DPI to include the drawer's top and bottom borders.
pub fn drawer_bounds(
    surface: PhysicalSize<u32>,
    scale: f64,
    ratio: f64,
    logical_height: f64,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let available = f64::from(surface.height);
    let height = (logical_height.max(HIT.1) * scale).min(available);
    let top = (available - height) * ratio.clamp(0., 1.);
    let first = top.floor() as u32;
    let last = ((top + height).ceil() as u32).min(surface.height);
    (
        PhysicalPosition::new(0, first as i32),
        PhysicalSize::new(surface.width, last - first),
    )
}

pub fn geometry(
    origin: PhysicalPosition<i32>,
    area: PhysicalSize<u32>,
    dpi: f64,
    side: DockSide,
    ratio: f64,
    open: bool,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let panel = if open {
        PanelSurface::Full
    } else {
        PanelSurface::Collapsed
    };
    geometry_for(origin, area, dpi, side, ratio, panel, SOURCE_COUNT)
}

pub fn resolve_snap_side(x: i32, width: u32, left: i32, w: u32) -> DockSide {
    let distance = i64::from(left) - i64::from(x);
    if distance * i64::from(HALF) + i64::from(w) < i64::from(width) {
        DockSide::Left
    } else {
        DockSide::Right
    }
}

pub fn snap_ratio(top: i32, height: u32, y: i32, h: u32, previous: f64) -> f64 {
    let travel = height.saturating_sub(h);
    if travel == 0 {
        return previous;
    }
    ((f64::from(y) - f64::from(top)) / f64::from(travel)).clamp(0., 1.)
}
