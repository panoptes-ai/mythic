// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use gpui::{
    App, Bounds, Context, FocusHandle, KeyBinding, Role, TitlebarOptions, Window, WindowAppearance,
    WindowBounds, WindowOptions, actions, div, prelude::*, px, rgb, size,
};
use std::{cell::Cell, process::ExitCode, rc::Rc};

actions!(desktop, [CloseWindow]);

struct FoundationView {
    focus: FocusHandle,
}

impl Render for FoundationView {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        div()
            .id("foundation")
            .role(Role::Application)
            .aria_label("Mythic desktop foundation")
            .track_focus(&self.focus)
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_6()
            .bg(rgb(if dark { 0x202020 } else { 0xfafafa }))
            .text_color(rgb(if dark { 0xf0f0f0 } else { 0x202020 }))
            .child(
                div()
                    .id("title")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label("Mythic")
                    .text_size(px(22.))
                    .child("Mythic"),
            )
            .child(
                div()
                    .id("subtitle")
                    .role(Role::Label)
                    .aria_label("Desktop foundation")
                    .text_size(px(14.))
                    .text_color(rgb(if dark { 0xb0b0b0 } else { 0x666666 }))
                    .child("Desktop foundation"),
            )
    }
}

#[cfg(target_os = "macos")]
fn run_application(launch: impl FnOnce(&mut App) + 'static) {
    gpui_platform::application().run(launch);
}

#[cfg(target_os = "linux")]
fn run_application(launch: impl FnOnce(&mut App) + 'static) {
    use gpui::{GraphicalEnvironment, WindowingRequest};

    let mut environment = GraphicalEnvironment::detect();
    let configured = |value: &std::ffi::OsString| !value.is_empty();
    let wayland = environment.wayland_display.as_ref().is_some_and(configured);
    if !wayland && !environment.x11_display.as_ref().is_some_and(configured) {
        eprintln!(
            "Cannot open Mythic: no Linux display is configured. Launch from a graphical Wayland/X11 session with a working GPU driver. See docs/development/desktop.md#troubleshooting."
        );
        return;
    }

    // GPUI 0.3 treats even an empty override as headless. Its window would
    // open successfully without a surface or a way for the user to close it.
    if std::env::var_os("GPUI_HEADLESS").is_some() {
        eprintln!("Cannot open Mythic: unset GPUI_HEADLESS to launch the desktop window.");
        return;
    }

    let display = if wayland {
        // Only GPUI's initial connection can consume a launcher-provided socket.
        if std::env::var_os("WAYLAND_SOCKET").is_some() {
            gpui_platform::application().run(launch);
            return;
        }
        // GPUI removes this from the environment when constructing the platform.
        environment.activation_token = std::env::var("XDG_ACTIVATION_TOKEN")
            .ok()
            .filter(|s| !s.is_empty());
        "WAYLAND_DISPLAY"
    } else {
        "DISPLAY"
    };

    // GPUI 0.3 panics on initial connection errors. Attach once through its
    // fallible API instead, before creating any window or querying displays.
    gpui_platform::application()
        .with_windowing(WindowingRequest::Headless)
        .run(move |cx| {
            let connection = cx.request_windowing(WindowingRequest::Windowed(environment));
            cx.spawn(async move |cx| {
                if connection.await.is_err() {
                    // Report the setting, never its value or the backend error.
                    eprintln!(
                        "Cannot open Mythic: display connection failed. Check {display} in your \
                         graphical session. See docs/development/desktop.md#troubleshooting."
                    );
                    cx.update(|cx| cx.quit());
                    return;
                }
                cx.update(launch);
            })
            .detach();
        });
}

pub fn run() -> ExitCode {
    let status = Rc::new(Cell::new(ExitCode::FAILURE));
    let window_status = status.clone();
    run_application(move |cx: &mut App| {
        #[cfg(target_os = "macos")]
        let close_key = "cmd-w";
        #[cfg(target_os = "linux")]
        let close_key = "ctrl-w";
        cx.bind_keys([KeyBinding::new(close_key, CloseWindow, None)]);
        // Application-lifetime subscription: quit after the sole window closes.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(800.), px(500.)), cx);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Mythic".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    focus.focus(window, cx);
                    FoundationView { focus }
                })
            },
        );
        // One finite startup task, owned by the application event loop. No
        // entity borrow crosses the window-creation await.
        cx.spawn(async move |cx| {
            match result.await {
                Ok(_) => {
                    window_status.set(ExitCode::SUCCESS);
                    cx.update(|cx| cx.activate(true));
                }
                Err(_) => {
                    // Do not echo backend payloads, which can contain host paths.
                    eprintln!("Cannot open Mythic's window. Check the display session, graphics drivers and OS dependencies in docs/development/desktop.md#troubleshooting.");
                    cx.update(|cx| cx.quit());
                }
            }
        }).detach();
    });
    status.get()
}
