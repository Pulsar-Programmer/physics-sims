//! Tiny keyboard-shortcut helper shared by the menu screens.
//!
//! The bracketed glyphs in the UI (e.g. `[=]`, `[S]`, `[F]`) double as hints:
//! typing the character inside the brackets triggers the associated action.

use bevy_egui::egui;

/// Returns `true` if the user typed `target` this frame.
///
/// Matches against egui's text input events (so it handles symbols like `=`,
/// `>` and `@` as well as letters), case-insensitively for ASCII letters.
///
/// Guard call sites with `!ctx.wants_keyboard_input()` so shortcuts don't fire
/// while the user is typing into a focused text field (e.g. the search box).
pub fn typed(ctx: &egui::Context, target: &str) -> bool {
    ctx.input(|i| {
        i.events.iter().any(|e| match e {
            egui::Event::Text(t) => t.eq_ignore_ascii_case(target),
            _ => false,
        })
    })
}
