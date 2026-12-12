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

pub fn run() -> ExitCode {
    // The environment indicates whether a Linux display may be available; it is
    // not proof that the display server or GPU is usable. GPUI owns that check.
    #[cfg(target_os = "linux")]
    if !["WAYLAND_DISPLAY", "DISPLAY"]
        .iter()
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
    {
        eprintln!(
            "Cannot open Mythic: no Linux display is configured. Launch from a graphical Wayland/X11 session with a working GPU driver. See docs/development/desktop.md#troubleshooting."
        );
        return ExitCode::FAILURE;
    }

    // GPUI 0.3 treats even an empty override as headless. Its window would
    // open successfully without a surface or a way for the user to close it.
    #[cfg(target_os = "linux")]
    if std::env::var_os("GPUI_HEADLESS").is_some() {
        eprintln!("Cannot open Mythic: unset GPUI_HEADLESS to launch the desktop window.");
        return ExitCode::FAILURE;
    }

    let failed = Rc::new(Cell::new(false));
    let window_failed = failed.clone();
    gpui_platform::application().run(move |cx: &mut App| {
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
        }).detach();
        let bounds = Bounds::centered(None, size(px(800.), px(500.)), cx);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions { title: Some("Mythic".into()), ..Default::default() }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                FoundationView { focus }
            }),
        );
        // One finite startup task, owned by the application event loop. No
        // entity borrow crosses the window-creation await.
        cx.spawn(async move |cx| {
            match result.await {
                Ok(_) => cx.update(|cx| cx.activate(true)),
                Err(_) => {
                    // Do not echo backend payloads, which can contain host paths.
                    eprintln!("Cannot open Mythic's window. Check the display session, graphics drivers and OS dependencies in docs/development/desktop.md#troubleshooting.");
                    window_failed.set(true);
                    cx.update(|cx| cx.quit());
                }
            }
        }).detach();
    });
    if failed.get() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
