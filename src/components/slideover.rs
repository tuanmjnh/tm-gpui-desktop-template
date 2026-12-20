use gpui::{
    deferred, div, prelude::*, px, AnyElement, App, ClickEvent, FontWeight, MouseButton,
    MouseDownEvent, ScrollHandle, SharedString, Window,
};

use super::theme::Theme;
use super::titlebar;
use super::widgets::{ghost_button, scrollbar_overlay};
use crate::i18n::t;
use crate::services::settings::Language;

/// Right-hand floating panel with a scrim below the titlebar. Backdrop click and
/// the header close button call `on_close`; `Escape` is handled by the app shell.
/// The header and optional footer stay fixed while the body scrolls.
#[allow(clippy::too_many_arguments)]
pub fn panel(
    theme: &Theme,
    lang: Language,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_backdrop: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    body: impl IntoElement,
    footer: Option<AnyElement>,
    scroll_handle: ScrollHandle,
) -> impl IntoElement {
    let theme = *theme;
    let title: SharedString = title.into();
    let subtitle: SharedString = subtitle.into();
    let has_footer = footer.is_some();
    let mut panel = div()
        .id("app-slideover-panel")
        .role(gpui::Role::Complementary)
        .aria_label(title.clone())
        .w(px(420.))
        .h_full()
        .bg(theme.panel)
        .border_1()
        .border_color(theme.border_strong)
        .shadow_lg()
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex_none()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.))
                .px(px(20.))
                .pt(px(18.))
                .pb(px(12.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_size(px(16.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(theme.muted)
                                .child(subtitle),
                        ),
                )
                .child(
                    ghost_button("slideover-close", t(lang, "common.close"), &theme)
                        .on_click(on_close),
                ),
        )
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .min_w(px(0.))
                .child(
                    div()
                        .id("slideover-body")
                        .flex_1()
                        .min_h(px(0.))
                        .w_full()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .overflow_y_scroll()
                        .track_scroll(&scroll_handle)
                        .px(px(20.))
                        .when(!has_footer, |style| style.pb(px(20.)))
                        .child(body),
                )
                .child(scrollbar_overlay(
                    "slideover-scrollbar",
                    scroll_handle.clone(),
                    theme,
                )),
        );
    if let Some(footer) = footer {
        panel = panel.child(
            div()
                .flex_none()
                .px(px(20.))
                .py(px(14.))
                .border_t_1()
                .border_color(theme.border)
                .child(footer),
        );
    }
    deferred(
        div()
            .id("app-slideover-backdrop")
            .absolute()
            .top(px(titlebar::HEIGHT))
            .left_0()
            .right_0()
            .bottom_0()
            .occlude()
            .flex()
            .justify_end()
            .bg(theme.scrim)
            .on_mouse_down(MouseButton::Left, on_backdrop)
            .child(panel),
    )
    .with_priority(500)
}
