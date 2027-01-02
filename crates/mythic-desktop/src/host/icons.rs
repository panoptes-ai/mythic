// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! The renderer can only load these compiled-in assets, never a path supplied
//! by the command palette, an inspected file or a draft.
use super::*;
use std::borrow::Cow;

pub(super) struct Assets;
const WORDMARK: &str = "wordmark.png";

pub(super) fn wordmark() -> impl IntoElement {
    gpui::img(WORDMARK).w(px(87.)).h(px(31.)).flex_none()
}

macro_rules! icons {
    ($($name:ident => $path:literal,)+) => {
        #[derive(Clone, Copy)]
        pub(super) enum Icon { $($name,)+ }

        impl Icon {
            pub fn draw(self) -> gpui::Svg {
                let path = match self { $(Self::$name => stringify!($name),)+ };
                gpui::svg().path(path).flex_none().size(px(15.)).text_color(rgb(BLUE))
            }
        }

        impl gpui::AssetSource for Assets {
            fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
                let bytes: &[u8] = match path {
                    WORDMARK => include_bytes!("../../../../branding/mythic-blue-on-white.png"),
                    $(stringify!($name) => concat!(
                        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
                        $path, r#""/></svg>"#
                    ).as_bytes(),)+
                    _ => return Ok(None),
                };
                Ok(Some(Cow::Borrowed(bytes)))
            }

            fn list(&self, _: &str) -> gpui::Result<Vec<gpui::SharedString>> {
                Ok(Vec::new())
            }
        }
    };
}

icons! {
    Spool => "M3 6c0-5 18-5 18 0s-18 5-18 0v12c0 5 18 5 18 0V6m-18 6c0 5 18 5 18 0",
    Gateway => "M17 8V4H3v16h14v-4m-7-4h13m-4-4 4 4-4 4",
    Apps => "M3 3h7v7H3ZM14 3h7v7h-7ZM3 14h7v7H3Zm11 0h7v7h-7Z",
    Code => "m7 6-6 6 6 6m10-12 6 6-6 6M14 2l-4 20",
    Refresh => "M21 3v6h-6m6 0a9 9 0 0 0-18 3m0 9v-6h6m-6 0a9 9 0 0 0 18-3",
    Circle => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0Z",
    Left => "M20 12H4m7-7-7 7 7 7",
    Right => "M4 12h16m-7-7 7 7-7 7",
    Next => "m9 6 6 6-6 6",
    Prev => "m15 6-6 6 6 6",
    Down => "m6 9 6 6 6-6",
    Swap => "m8 8 4-4 4 4m0 8-4 4-4-4",
    Search => "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0Zm-2 5 6 6",
    Sidebar => "M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2Zm4 0v16",
    Rail => "M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2Zm10 0v16",
    Sheet => "M5 3h10l4 4v14H5ZM14 3v5h5M9 12h6m-6 4h5",
    Pencil => "M14 5h-9q-2 0-2 2v12q0 2 2 2h12q2 0 2-2v-8M10 14l1-4 8-8 3 3-8 8Z",
    Branch => "M6 14V3m0 11c0-6 12 0 12-6M9 17a3 3 0 1 1-6 0 3 3 0 1 1 6 0ZM21 5a3 3 0 1 1-6 0 3 3 0 1 1 6 0Z",
    Unlink => "M9 14 14 9M7 7 4 4M7 3V2M3 7H2m15 10 3 3m-3 1v1m4-5h1M10 6l2-2a5 5 0 1 1 7 7l-2 2M6 10l-2 2a5 5 0 1 0 7 7l2-2",
    Layers => "m2 7 10-5 10 5-10 5Zm0 5 10 5 10-5M2 17l10 5 10-5",
    Folder => "M2 6q0-2 2-2h5l2 3h9q2 0 2 2v9q0 2-2 2H4q-2 0-2-2ZM2 10h20",
    Braces => "M9 3H8Q6 3 6 5v4q0 3-3 3 3 0 3 3v4q0 2 2 2h1M15 3h1q2 0 2 2v4q0 3 3 3-3 0-3 3v4q0 2-2 2h-1",
    Mark => "M6 4q0-1 1-1h10q1 0 1 1v17l-6-4-6 4Z",
    Terminal => "m4 6 6 6-6 6m9 0h7",
    Check => "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-13 0 3 3 5-6",
    Pin => "m14 3 7 7-3 1-5 5-1 5-9-9 5-1 5-5ZM8 16l-5 5",
    Wrap => "M3 6h18M3 12h14a3.5 3.5 0 1 1 0 7h-4m3-3-3 3 3 3M3 18h5",
    Expand => "M4 9V4h5m6 0h5v5m0 6v5h-5m-6 0H4v-5",
    Function => "M18 4h-2q-3 0-4 4l-2 9q-1 4-4 4H5M7 12h10",
    Pulse => "M2 12h5l3-9 4 18 3-9h5",
    Northeast => "M6 18 18 6M7 6h11v11",
    X => "M6 6l12 12M6 18 18 6",
    Edit => "m3 17 1-4L15 2l4 4L8 17l-5 1Zm10-13 4 4M3 21h18",
    Alert => "M12 8v5m0 3v.25M10 4Q12 .5 14 4l8 14q1 2-1.5 2h-17Q1 20 2 18Z",
    Record => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM10 8l6 4-6 4Z",
    Lock => "M5 10h14v11H5ZM8 10V7a4 4 0 1 1 8 0v3m-4 4v3",
    Keyboard => "M3 5h18q1 0 1 1v12q0 1-1 1H3q-1 0-1-1V6q0-1 1-1ZM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8",
    Clock => "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM12 7v5l3 2",
}
