use quota_rim::window_dock::{
    PanelSurface, drawer_bounds, geometry, geometry_for, rail_bounds, resolve_snap_side,
    snap_ratio, surface_dimensions,
};
use quota_rim_core::config::{DisplayMode, DockSide};
use tauri::{PhysicalPosition, PhysicalSize};

const SCALE: f64 = 1.5;
const SCREEN_X: i32 = -1920;
const WORK_TOP: i32 = 40;
const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1040;
const FULL_PANEL_PHYSICAL: u32 = 522;
const MINIMAL_PANEL_PHYSICAL: u32 = 402;
const RAIL_PHYSICAL: u32 = 15;
const MIDPOINT: f64 = 0.5;
const HALF: u32 = 2;
const SMALL_HEIGHT: u32 = 480;
const FIVE_ITEMS: usize = 5;
const LEFT_DRAG_X: i32 = 200;
const RIGHT_DRAG_X: i32 = 1400;
const DRAG_WINDOW_W: u32 = 268;

#[test]
fn menu_grows_short_surfaces_and_preserves_larger_panels() {
    const MENU_MINIMUM: (f64, f64) = (268., 296.);
    const THREE_ITEMS: usize = 3;
    const MANY_ITEMS: usize = 8;
    let menu = PanelSurface::Menu(DisplayMode::Minimal);
    for count in [0, 1, THREE_ITEMS, FIVE_ITEMS] {
        assert_eq!(surface_dimensions(menu, count), MENU_MINIMUM);
        assert!(surface_dimensions(PanelSurface::Minimal, count).1 < MENU_MINIMUM.1);
    }
    assert_eq!(
        surface_dimensions(menu, MANY_ITEMS),
        surface_dimensions(PanelSurface::Minimal, MANY_ITEMS)
    );
    assert_eq!(
        surface_dimensions(PanelSurface::Menu(DisplayMode::Full), 1),
        surface_dimensions(PanelSurface::Full, 1)
    );

    let origin = PhysicalPosition::new(SCREEN_X, WORK_TOP);
    let tiny = PhysicalSize::new(MINIMAL_PANEL_PHYSICAL, RAIL_PHYSICAL);
    let (pos, size) = geometry_for(origin, tiny, SCALE, DockSide::Right, MIDPOINT, menu, 1);
    assert_eq!((pos, size), (origin, tiny));
}

#[test]
fn high_dpi_dock_uses_physical_work_area_on_negative_monitor() {
    let origin = PhysicalPosition::new(SCREEN_X, WORK_TOP);
    let work = PhysicalSize::new(WIDTH, HEIGHT);
    let (pos, size) = geometry(origin, work, SCALE, DockSide::Right, MIDPOINT, false);
    assert_eq!(size.width, RAIL_PHYSICAL);
    assert_eq!(pos.x + size.width as i32, 0);
    assert_eq!(
        pos.y,
        WORK_TOP + (HEIGHT - size.height).div_ceil(HALF) as i32
    );
    let (pos, size) = geometry(origin, work, SCALE, DockSide::Left, 1., true);
    assert_eq!(size.width, FULL_PANEL_PHYSICAL);
    assert_eq!(pos.x, SCREEN_X);
    assert_eq!(pos.y + size.height as i32, WORK_TOP + HEIGHT as i32);
}

#[test]
fn minimal_surface_is_compact_and_magnetic_snap_picks_nearest_edge() {
    let origin = PhysicalPosition::new(0, WORK_TOP);
    let work = PhysicalSize::new(WIDTH, HEIGHT);
    let (_, mini_size) = geometry_for(
        origin,
        work,
        SCALE,
        DockSide::Right,
        MIDPOINT,
        PanelSurface::Minimal,
        FIVE_ITEMS,
    );
    let (_, full_size) = geometry_for(
        origin,
        work,
        SCALE,
        DockSide::Right,
        MIDPOINT,
        PanelSurface::Full,
        FIVE_ITEMS,
    );
    assert_eq!(mini_size.width, MINIMAL_PANEL_PHYSICAL);
    assert!(mini_size.height < full_size.height);
    assert_eq!(
        resolve_snap_side(0, WIDTH, LEFT_DRAG_X, DRAG_WINDOW_W),
        DockSide::Left
    );
    assert_eq!(
        resolve_snap_side(0, WIDTH, RIGHT_DRAG_X, DRAG_WINDOW_W),
        DockSide::Right
    );
}

#[test]
fn collapsed_region_stays_on_the_same_screen_edge_in_both_modes() {
    const FRACTIONAL_DPI: f64 = 1.25;
    const OFF_CENTER: f64 = 0.27;
    let origin = PhysicalPosition::new(SCREEN_X, WORK_TOP);
    let work = PhysicalSize::new(WIDTH, HEIGHT);
    for dpi in [1., FRACTIONAL_DPI, SCALE] {
        for side in [DockSide::Left, DockSide::Right] {
            for ratio in [0., OFF_CENTER, MIDPOINT, 1.] {
                let (rail, hit) = geometry(origin, work, dpi, side, ratio, false);
                for mode in [
                    PanelSurface::Minimal,
                    PanelSurface::Full,
                    PanelSurface::Menu(DisplayMode::Minimal),
                ] {
                    let (panel, size) =
                        geometry_for(origin, work, dpi, side, ratio, mode, FIVE_ITEMS);
                    let (offset, region) = rail_bounds(size, dpi, side, ratio);
                    assert_eq!(region, hit);
                    assert_eq!(panel.x + offset.x, rail.x);
                    // The two Y positions round independently at fractional scales.
                    assert!((panel.y + offset.y).abs_diff(rail.y) <= 1);
                    assert!(offset.y >= 0 && offset.y as u32 + region.height <= size.height);
                }
            }
        }
    }
}

#[test]
fn fitted_region_follows_the_rail_on_fractional_displays() {
    const QUARTER_SCALE: f64 = 1.25;
    const DOCK: f64 = 0.27;
    const SHORT: f64 = 154.4;
    const DETAILS: f64 = 465.6;
    const OVERSIZE: f64 = 1400.;
    for scale in [1., QUARTER_SCALE, SCALE] {
        let (width, cap) = surface_dimensions(PanelSurface::Full, 1);
        let surface = tauri::LogicalSize::new(width, cap).to_physical(scale);
        for ratio in [0., DOCK, MIDPOINT, 1.] {
            for height in [SHORT, DETAILS, cap, OVERSIZE] {
                let (at, size) = drawer_bounds(surface, scale, ratio, height);
                let expected = (height * scale).min(f64::from(surface.height));
                let start = (f64::from(surface.height) - expected) * ratio;
                let top = f64::from(at.y);
                let end = top + f64::from(size.height);
                assert_eq!(at.x, 0);
                assert_eq!(size.width, surface.width);
                assert!(top <= start && start - top < 1.);
                assert!(end >= start + expected && end - start - expected < 1.);
                let (rail, hit) = rail_bounds(surface, scale, DockSide::Right, ratio);
                assert!(at.y <= rail.y);
                assert!(at.y as u32 + size.height >= rail.y as u32 + hit.height);
            }
        }
    }
}

#[test]
fn dragging_beyond_the_work_area_clamps_or_preserves_the_ratio() {
    assert_eq!(
        snap_ratio(WORK_TOP, HEIGHT, SCREEN_X, SMALL_HEIGHT, MIDPOINT),
        0.
    );
    assert_eq!(
        snap_ratio(WORK_TOP, HEIGHT, HEIGHT as i32, SMALL_HEIGHT, MIDPOINT),
        1.
    );
    assert_eq!(
        snap_ratio(WORK_TOP, SMALL_HEIGHT, 0, HEIGHT, MIDPOINT),
        MIDPOINT
    );
}

#[test]
fn short_work_area_caps_drawer_height() {
    let (pos, size) = geometry(
        PhysicalPosition::new(0, WORK_TOP),
        PhysicalSize::new(WIDTH, SMALL_HEIGHT),
        SCALE,
        DockSide::Right,
        1.,
        true,
    );
    assert_eq!(size.height, SMALL_HEIGHT);
    assert_eq!(pos.y, WORK_TOP);
}
