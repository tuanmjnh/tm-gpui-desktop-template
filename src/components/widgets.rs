use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{
    div, point, prelude::*, px, relative, size, transparent_black, BorderStyle, Bounds, Corners,
    DispatchPhase, Div, Edges, ElementId, FontWeight, Hsla, MouseButton, Role, ScrollHandle,
    SharedString, Stateful,
};

use super::icons::{icon, Icon};
use super::theme::Theme;

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Clip to a character budget so long URLs and paths never blow up a row.
pub fn truncate(text: &str, max_chars: usize) -> String {
    let mut out: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        out.push('…');
    }
    out
}

fn scrollbar_thumb(
    handle: &ScrollHandle,
) -> Option<(Bounds<gpui::Pixels>, gpui::Pixels, f32, gpui::Pixels)> {
    let bounds = handle.bounds();
    let viewport = bounds.size.height;
    let max = handle.max_offset().y;
    if max <= px(0.) || viewport <= px(0.) {
        return None;
    }
    let viewport_f = viewport.as_f32();
    let content_f = viewport_f + max.as_f32();
    let thumb_h = px((viewport_f * viewport_f / content_f.max(1.))
        .max(32.)
        .min(viewport_f));
    let fraction = (-handle.offset().y.as_f32() / max.as_f32()).clamp(0., 1.);
    let thumb_top = bounds.top() + (viewport - thumb_h) * fraction;
    Some((bounds, max, thumb_h.as_f32(), thumb_top))
}

fn set_scroll_from_thumb(handle: &ScrollHandle, thumb_top: gpui::Pixels, grab: f32) {
    let Some((bounds, max, thumb_h, _)) = scrollbar_thumb(handle) else {
        return;
    };
    let viewport = bounds.size.height;
    let min_top = bounds.top();
    let max_top = bounds.bottom() - px(thumb_h);
    let new_top = (thumb_top - px(grab)).clamp(min_top, max_top.max(min_top));
    let span = viewport.as_f32() - thumb_h;
    let fraction = if span > 1. {
        ((new_top - min_top).as_f32() / span).clamp(0., 1.)
    } else {
        0.
    };
    handle.set_offset(point(px(0.), px(-(max.as_f32() * fraction))));
}

thread_local! {
    /// Grab offset inside the dragged thumb, kept across re-renders.
    static SCROLL_DRAGS: RefCell<HashMap<&'static str, f32>> = RefCell::new(HashMap::new());
}

fn drag_grab(id: &'static str) -> Option<f32> {
    SCROLL_DRAGS.with(|drags| drags.borrow().get(id).copied())
}

fn set_drag_grab(id: &'static str, grab: Option<f32>) {
    SCROLL_DRAGS.with(|drags| match grab {
        Some(grab) => {
            drags.borrow_mut().insert(id, grab);
        }
        None => {
            drags.borrow_mut().remove(id);
        }
    });
}

/// Visible vertical scrollbar overlay for a scrollable container.
///
/// GPUI 0.3 does not paint scrollbars for `overflow_y_scroll`, so this canvas
/// reads the live `ScrollHandle` offset and paints a track and thumb on every
/// frame. Mouse handling is registered window-wide during paint (see GPUI's
/// data_table example) so dragging keeps working when the pointer leaves the
/// 12px track.
pub fn scrollbar_overlay(id: &'static str, handle: ScrollHandle, theme: Theme) -> impl IntoElement {
    let paint_handle = handle.clone();

    div()
        .id(id)
        .absolute()
        .top(px(0.))
        .bottom(px(0.))
        .right(px(0.))
        .w(px(12.))
        .cursor_pointer()
        .child(
            gpui::canvas(
                move |_bounds, _window, _cx| paint_handle.clone(),
                move |bounds, handle, window, _cx| {
                    let Some((_scroll_bounds, _max, thumb_h, thumb_top)) = scrollbar_thumb(&handle)
                    else {
                        return;
                    };
                    let viewport = handle.bounds().size.height;
                    let width = px(8.);
                    let x = bounds.right() - width - px(2.);
                    let corner = theme.r(4.);
                    let track_bounds = Bounds::new(
                        point(x, bounds.top() + px(2.)),
                        size(width, (viewport - px(4.)).max(px(0.))),
                    );
                    let thumb_paint_bounds = Bounds::new(
                        point(x, thumb_top + px(2.)),
                        size(width, (px(thumb_h) - px(4.)).max(px(12.))),
                    );
                    // Hit regions cover the full 12px overlay column so clicks/drags
                    // anywhere in the scrollbar gutter register, not just the 8px thumb.
                    let thumb_hit = Bounds::new(
                        point(bounds.left(), thumb_top),
                        size(bounds.size.width, px(thumb_h)),
                    );
                    let track_hit = Bounds::new(
                        point(bounds.left(), bounds.top()),
                        size(bounds.size.width, viewport),
                    );

                    window.paint_quad(gpui::quad(
                        track_bounds,
                        Corners::all(corner),
                        theme.border.opacity(0.55),
                        Edges::all(px(0.)),
                        transparent_black(),
                        BorderStyle::default(),
                    ));
                    window.paint_quad(gpui::quad(
                        thumb_paint_bounds,
                        Corners::all(corner),
                        theme.muted.opacity(0.8),
                        Edges::all(px(0.)),
                        transparent_black(),
                        BorderStyle::default(),
                    ));

                    // Mouse down: start a drag (or jump when clicking the track).
                    let track_hit_down = track_hit;
                    let thumb_hit_down = thumb_hit;
                    let handle_down = handle.clone();
                    window.on_mouse_event(move |ev: &gpui::MouseDownEvent, phase, window, _cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        if ev.button != MouseButton::Left {
                            return;
                        }
                        if !track_hit_down.contains(&ev.position) {
                            return;
                        }
                        let on_thumb = thumb_hit_down.contains(&ev.position);
                        let grab = if on_thumb {
                            (ev.position.y - thumb_hit_down.origin.y).as_f32()
                        } else {
                            thumb_h / 2.
                        };
                        set_drag_grab(id, Some(grab));
                        if !on_thumb {
                            set_scroll_from_thumb(&handle_down, ev.position.y, grab);
                        }
                        window.refresh();
                    });

                    // Mouse move: drag the thumb while the button is held.
                    let handle_move = handle.clone();
                    window.on_mouse_event(move |ev: &gpui::MouseMoveEvent, phase, window, _cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        if !ev.dragging() {
                            // Button released; make sure state is cleared.
                            set_drag_grab(id, None);
                            return;
                        }
                        let Some(grab) = drag_grab(id) else {
                            return;
                        };
                        set_scroll_from_thumb(&handle_move, ev.position.y, grab);
                        window.refresh();
                    });

                    // Mouse up (and up-out): end the drag.
                    window.on_mouse_event(move |_: &gpui::MouseUpEvent, phase, _window, _cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        set_drag_grab(id, None);
                    });
                },
            )
            .size_full(),
        )
}
fn base_button(id: impl Into<ElementId>, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .h(px(32.))
        .px(px(12.))
        .py(px(0.))
        .rounded(theme.r(8.))
        .border_1()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
}

fn primary_style(id: impl Into<ElementId>, theme: &Theme) -> Stateful<Div> {
    let theme = *theme;
    base_button(id, &theme)
        .bg(theme.accent)
        .border_color(theme.accent)
        .text_color(theme.on_accent)
        .hover(move |s| s.bg(theme.accent_hover).border_color(theme.accent_hover))
}

fn secondary_style(id: impl Into<ElementId>, theme: &Theme) -> Stateful<Div> {
    let theme = *theme;
    base_button(id, &theme)
        .bg(theme.surface)
        .border_color(theme.border_strong)
        .text_color(theme.text)
        .hover(move |s| s.bg(theme.surface_hover))
}

fn ghost_style(id: impl Into<ElementId>, theme: &Theme) -> Stateful<Div> {
    let theme = *theme;
    base_button(id, &theme)
        .bg(gpui::transparent_black())
        .border_color(gpui::transparent_black())
        .text_color(theme.muted)
        .hover(move |s| s.bg(theme.surface_hover).text_color(theme.text))
}

fn danger_style(id: impl Into<ElementId>, theme: &Theme) -> Stateful<Div> {
    let theme = *theme;
    base_button(id, &theme)
        .bg(theme.danger_bg())
        .border_color(theme.danger)
        .text_color(theme.danger)
        .hover(move |s| s.bg(theme.danger).text_color(theme.on_accent))
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    primary_style(id, theme).child(label.into())
}

pub fn button_with_icon(
    id: impl Into<ElementId>,
    icon_value: Icon,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    primary_style(id, theme)
        .child(icon(icon_value, 14., theme.on_accent))
        .child(label.into())
}

pub fn secondary_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    secondary_style(id, theme).child(label.into())
}

pub fn secondary_button_with_icon(
    id: impl Into<ElementId>,
    icon_value: Icon,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    secondary_style(id, theme)
        .child(icon(icon_value, 14., theme.text))
        .child(label.into())
}

pub fn ghost_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    ghost_style(id, theme).child(label.into())
}

pub fn ghost_button_with_icon(
    id: impl Into<ElementId>,
    icon_value: Icon,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    ghost_style(id, theme)
        .child(icon(icon_value, 14., theme.muted))
        .child(label.into())
}

pub fn danger_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    danger_style(id, theme).child(label.into())
}

pub fn danger_button_with_icon(
    id: impl Into<ElementId>,
    icon_value: Icon,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    danger_style(id, theme)
        .child(icon(icon_value, 14., theme.danger))
        .child(label.into())
}

/// Square icon-only button (32x32) used for compact toolbar actions.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon_value: Icon,
    label: impl Into<SharedString>,
    theme: &Theme,
) -> Stateful<Div> {
    let theme = *theme;
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .size(px(32.))
        .rounded(theme.r(8.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(theme.surface_hover))
        .child(icon(icon_value, 15., theme.muted))
}

pub fn badge(label: impl Into<SharedString>, fg: Hsla, bg: Hsla, theme: &Theme) -> Div {
    div()
        .px(px(8.))
        .py(px(2.))
        .rounded(theme.r(999.))
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .bg(bg)
        .child(label.into())
}

pub fn card(theme: &Theme) -> Div {
    div()
        .w_full()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
        .rounded(theme.r(12.))
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .shadow_2xs()
}

pub fn progress_bar(fraction: f32, color: Hsla, track: Hsla, theme: &Theme) -> Div {
    let fraction = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let corner = theme.r(999.);
    div().h(px(6.)).w_full().rounded(corner).bg(track).child(
        div()
            .h_full()
            .w(relative(fraction))
            .rounded(corner)
            .bg(color),
    )
}

/// Checkbox-like toggle. The caller wires `on_click` to flip its own state.
pub fn switch(id: impl Into<ElementId>, checked: bool, theme: &Theme) -> Stateful<Div> {
    let theme = *theme;
    let (track, knob) = if checked {
        (theme.accent, theme.on_accent)
    } else {
        (theme.border_strong, theme.muted)
    };
    div()
        .id(id)
        .role(Role::CheckBox)
        .flex()
        .items_center()
        .w(px(34.))
        .h(px(18.))
        .p(px(2.))
        .rounded(theme.r(999.))
        .bg(track)
        .cursor_pointer()
        .when(checked, |s| s.justify_end())
        .child(div().size(px(14.)).rounded(theme.r(999.)).bg(knob))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_byte_counts() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.00 GB");
    }

    #[test]
    fn truncates_by_characters_not_bytes() {
        assert_eq!(truncate("hello", 5), "hello");
        assert_eq!(truncate("hello world", 5), "hello…");
        assert_eq!(truncate("tệp tin dài", 4), "tệp …");
    }
}
