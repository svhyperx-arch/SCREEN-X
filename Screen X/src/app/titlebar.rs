//! Custom macOS-style frameless title bar, traffic light window controls, rounded window border,
//! and 8-direction resize handles for SCREEN X.

use eframe::egui::{
    self, Align2, Color32, ColorImage, CornerRadius, CursorIcon, FontId, Order, PointerButton,
    Pos2, Rect, ResizeDirection, Sense, Stroke, TextureHandle, TextureOptions, ViewportCommand,
    pos2, vec2,
};

use super::theme::{TEXT, TEXT_SECONDARY};

/// Height of the custom title bar in logical points.
pub(super) const TITLE_BAR_HEIGHT: f32 = 36.0;
/// Outer corner radius of the frameless window when not maximized.
pub(super) const WINDOW_CORNER_RADIUS: u8 = 12;

const DOT_DIAMETER: f32 = 13.0;
const DOT_RADIUS: f32 = DOT_DIAMETER * 0.5;
const DOT_GAP: f32 = 8.0;
const DOT_STEP: f32 = DOT_DIAMETER + DOT_GAP;
/// Distance from the right edge of the window to the center of the rightmost (red) dot,
/// aligned concentrically with the 12 px corner curve and 36 px title bar height.
const RIGHT_CENTER_INSET: f32 = 18.0;
const LEFT_PAD: f32 = 12.0;
const ICON_SIZE: f32 = 18.0;
const ICON_TEXT_GAP: f32 = 8.0;

const RESIZE_EDGE: f32 = 5.0;
const RESIZE_CORNER: f32 = 10.0;

const TRAFFIC_GREEN: Color32 = Color32::from_rgb(0x27, 0xC9, 0x3F);
const TRAFFIC_YELLOW: Color32 = Color32::from_rgb(0xFF, 0xBD, 0x2E);
const TRAFFIC_RED: Color32 = Color32::from_rgb(0xFF, 0x5F, 0x56);
const TRAFFIC_UNFOCUSED: Color32 = Color32::from_rgb(0x4A, 0x4A, 0x4F);

const SYMBOL_GREEN: Color32 = Color32::from_rgb(0x0B, 0x4D, 0x16);
const SYMBOL_YELLOW: Color32 = Color32::from_rgb(0x6B, 0x46, 0x05);
const SYMBOL_RED: Color32 = Color32::from_rgb(0x5E, 0x10, 0x0D);

/// Corner radius of the window frame: 12 px normally, 0 px when maximized so it fits flush.
pub(super) fn window_corner_radius(maximized: bool) -> u8 {
    if maximized { 0 } else { WINDOW_CORNER_RADIUS }
}

/// Lazily uploads the 32x32 app icon for the custom title bar.
pub(super) fn title_icon_texture<'a>(
    ctx: &egui::Context,
    slot: &'a mut Option<TextureHandle>,
) -> &'a TextureHandle {
    slot.get_or_insert_with(|| {
        let image = ColorImage::from_rgba_unmultiplied([32, 32], crate::TRAY_ICON_RGBA);
        ctx.load_texture("title_bar_icon", image, TextureOptions::LINEAR)
    })
}

/// Paints and handles interaction for the custom macOS-style title bar.
pub(super) fn show_title_bar(
    ui: &mut egui::Ui,
    icon: &TextureHandle,
    maximized: bool,
    focused: bool,
) {
    let rect = ui.max_rect();
    let cy = rect.center().y;
    let ctx = ui.ctx();

    // Right-side traffic light centers (left to right: Green = Maximize, Yellow = Minimize, Red = Close).
    let cx_red = rect.right() - RIGHT_CENTER_INSET;
    let cx_yellow = cx_red - DOT_STEP;
    let cx_green = cx_yellow - DOT_STEP;
    let group_rect = Rect::from_min_max(
        pos2(cx_green - DOT_RADIUS - 4.0, cy - DOT_RADIUS - 4.0),
        pos2(cx_red + DOT_RADIUS + 4.0, cy + DOT_RADIUS + 4.0),
    );

    // Drag & double-click area spans the title bar up to the traffic light group, inset from the
    // resize border when not maximized so edge resizing never conflicts with dragging.
    let inset = if maximized { 0.0 } else { RESIZE_EDGE };
    let drag_rect = Rect::from_min_max(
        pos2(rect.left() + inset, rect.top() + inset),
        pos2((group_rect.left() - 4.0).max(rect.left() + inset), rect.bottom()),
    );
    let drag_response = ui.interact(drag_rect, ui.scope_id().with("title_bar_drag"), Sense::click_and_drag());
    if drag_response.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if drag_response.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }

    // Left side: SCREEN X icon + title text.
    let painter = ui.painter();
    let icon_rect = Rect::from_min_size(pos2(rect.left() + LEFT_PAD, cy - ICON_SIZE * 0.5), vec2(ICON_SIZE, ICON_SIZE));
    painter.image(icon.id(), icon_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    let title_color = if focused { TEXT } else { TEXT_SECONDARY };
    painter.text(
        pos2(icon_rect.right() + ICON_TEXT_GAP, cy),
        Align2::LEFT_CENTER,
        "SCREEN X",
        FontId::proportional(12.5),
        title_color,
    );

    // Group hover check on the background layer so modals/menus above never light up the buttons.
    let group_hovered = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|pos| {
        group_rect.contains(pos) && ctx.layer_id_at(pos).is_none_or(|l| l.order == Order::Background)
    });

    let buttons = [
        ("traffic_maximize", cx_green, TRAFFIC_GREEN, SYMBOL_GREEN, TrafficKind::Maximize),
        ("traffic_minimize", cx_yellow, TRAFFIC_YELLOW, SYMBOL_YELLOW, TrafficKind::Minimize),
        ("traffic_close", cx_red, TRAFFIC_RED, SYMBOL_RED, TrafficKind::Close),
    ];

    for (id, cx, active_color, symbol_color, kind) in buttons {
        let center = pos2(cx, cy);
        let hit_rect = Rect::from_center_size(center, vec2(17.0, 22.0));
        let response = ui.interact(hit_rect, ui.scope_id().with(id), Sense::click());

        let fill = traffic_fill(active_color, focused, group_hovered, response.is_pointer_button_down_on());
        let p = ui.painter();
        p.circle_filled(center, DOT_RADIUS, fill);
        p.circle_stroke(center, DOT_RADIUS - 0.25, Stroke::new(0.5, Color32::from_black_alpha(45)));

        if group_hovered {
            paint_traffic_symbol(p, center, kind, symbol_color);
        }

        if response.clicked() {
            match kind {
                TrafficKind::Maximize => ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized)),
                TrafficKind::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                TrafficKind::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TrafficKind {
    Maximize,
    Minimize,
    Close,
}

fn traffic_fill(active: Color32, focused: bool, group_hovered: bool, pressed: bool) -> Color32 {
    if !focused && !group_hovered {
        return TRAFFIC_UNFOCUSED;
    }
    if pressed {
        Color32::from_rgb(
            (u16::from(active.r()) * 82 / 100) as u8,
            (u16::from(active.g()) * 82 / 100) as u8,
            (u16::from(active.b()) * 82 / 100) as u8,
        )
    } else {
        active
    }
}

fn paint_traffic_symbol(painter: &egui::Painter, c: Pos2, kind: TrafficKind, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    match kind {
        TrafficKind::Maximize => {
            painter.line_segment([pos2(c.x - 2.8, c.y), pos2(c.x + 2.8, c.y)], stroke);
            painter.line_segment([pos2(c.x, c.y - 2.8), pos2(c.x, c.y + 2.8)], stroke);
        }
        TrafficKind::Minimize => {
            painter.line_segment([pos2(c.x - 3.0, c.y), pos2(c.x + 3.0, c.y)], stroke);
        }
        TrafficKind::Close => {
            painter.line_segment([pos2(c.x - 2.4, c.y - 2.4), pos2(c.x + 2.4, c.y + 2.4)], stroke);
            painter.line_segment([pos2(c.x - 2.4, c.y + 2.4), pos2(c.x + 2.4, c.y - 2.4)], stroke);
        }
    }
}

/// Paints the subtle 1 px outer window hairline around the rounded window when not maximized.
pub(super) fn paint_window_border(ui: &egui::Ui, window_rect: Rect, maximized: bool) {
    if maximized {
        return;
    }
    // Subtle 1 px border: rgba(255, 255, 255, 0.08).
    let stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20));
    ui.painter().rect_stroke(
        window_rect,
        CornerRadius::same(WINDOW_CORNER_RADIUS),
        stroke,
        egui::StrokeKind::Inside,
    );
}

/// Detects pointer hover/press along the outer edges and corners of the frameless window and
/// triggers native OS resizing (`ViewportCommand::BeginResize`) in all 8 directions.
pub(super) fn handle_window_resize(ctx: &egui::Context, window_rect: Rect) {
    // Do not disturb an internal drag (slider, preview layer, etc.).
    if ctx.dragged_id().is_some() {
        return;
    }
    let (hover_pos, primary_pressed) = ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed()));
    let Some(pos) = hover_pos else { return };
    if ctx.layer_id_at(pos).is_some_and(|l| l.order != Order::Background) {
        return;
    }
    let Some(dir) = resize_direction(window_rect, pos) else { return };
    ctx.set_cursor_icon(resize_cursor(dir));
    if primary_pressed {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

/// Which outer edge or corner of `rect` contains `pos`, if any.
pub(super) fn resize_direction(rect: Rect, pos: Pos2) -> Option<ResizeDirection> {
    if !rect.contains(pos) {
        return None;
    }
    let near_left = pos.x - rect.left() <= RESIZE_EDGE;
    let near_right = rect.right() - pos.x <= RESIZE_EDGE;
    let near_top = pos.y - rect.top() <= RESIZE_EDGE;
    let near_bottom = rect.bottom() - pos.y <= RESIZE_EDGE;

    let corner_left = pos.x - rect.left() <= RESIZE_CORNER;
    let corner_right = rect.right() - pos.x <= RESIZE_CORNER;
    let corner_top = pos.y - rect.top() <= RESIZE_CORNER;
    let corner_bottom = rect.bottom() - pos.y <= RESIZE_CORNER;

    if (near_top && corner_left) || (near_left && corner_top) {
        Some(ResizeDirection::NorthWest)
    } else if (near_top && corner_right) || (near_right && corner_top) {
        Some(ResizeDirection::NorthEast)
    } else if (near_bottom && corner_left) || (near_left && corner_bottom) {
        Some(ResizeDirection::SouthWest)
    } else if (near_bottom && corner_right) || (near_right && corner_bottom) {
        Some(ResizeDirection::SouthEast)
    } else if near_top {
        Some(ResizeDirection::North)
    } else if near_bottom {
        Some(ResizeDirection::South)
    } else if near_left {
        Some(ResizeDirection::West)
    } else if near_right {
        Some(ResizeDirection::East)
    } else {
        None
    }
}

fn resize_cursor(dir: ResizeDirection) -> CursorIcon {
    match dir {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_radius_squares_off_when_maximized() {
        assert_eq!(window_corner_radius(false), WINDOW_CORNER_RADIUS);
        assert_eq!(window_corner_radius(true), 0);
    }

    #[test]
    fn traffic_lights_dim_when_unfocused_and_brighten_on_hover() {
        assert_eq!(traffic_fill(TRAFFIC_RED, false, false, false), TRAFFIC_UNFOCUSED);
        assert_eq!(traffic_fill(TRAFFIC_YELLOW, false, false, false), TRAFFIC_UNFOCUSED);
        assert_eq!(traffic_fill(TRAFFIC_GREEN, false, false, false), TRAFFIC_UNFOCUSED);
        assert_eq!(traffic_fill(TRAFFIC_RED, true, false, false), TRAFFIC_RED);
        assert_eq!(traffic_fill(TRAFFIC_RED, false, true, false), TRAFFIC_RED);
        assert_ne!(traffic_fill(TRAFFIC_GREEN, true, true, true), TRAFFIC_GREEN);
    }

    #[test]
    fn resize_direction_covers_all_eight_edges_and_corners() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 700.0));
        assert_eq!(resize_direction(r, pos2(2.0, 2.0)), Some(ResizeDirection::NorthWest));
        assert_eq!(resize_direction(r, pos2(8.0, 2.0)), Some(ResizeDirection::NorthWest));
        assert_eq!(resize_direction(r, pos2(998.0, 2.0)), Some(ResizeDirection::NorthEast));
        assert_eq!(resize_direction(r, pos2(2.0, 698.0)), Some(ResizeDirection::SouthWest));
        assert_eq!(resize_direction(r, pos2(998.0, 698.0)), Some(ResizeDirection::SouthEast));
        assert_eq!(resize_direction(r, pos2(500.0, 2.0)), Some(ResizeDirection::North));
        assert_eq!(resize_direction(r, pos2(500.0, 698.0)), Some(ResizeDirection::South));
        assert_eq!(resize_direction(r, pos2(2.0, 350.0)), Some(ResizeDirection::West));
        assert_eq!(resize_direction(r, pos2(998.0, 350.0)), Some(ResizeDirection::East));
        // Interior and outside: no resize.
        assert_eq!(resize_direction(r, pos2(500.0, 350.0)), None);
        assert_eq!(resize_direction(r, pos2(982.0, 18.0)), None, "red close button is clear of the resize zone");
        assert_eq!(resize_direction(r, pos2(-2.0, 10.0)), None);
    }
}
