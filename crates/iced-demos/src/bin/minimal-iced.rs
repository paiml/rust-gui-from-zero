//! `minimal-iced` — +/-/clear counter.
//!
//! **Provable contract:** `MINIMAL_CLEAR_RESETS` — Clear always zeroes the
//! value regardless of prior state.

use contracts::assert_invariant;
use iced::widget::{button, column, text};
use iced::Element;
use iced_demos::minimal::{check_clear_resets_to_zero, Message, MinimalApp};

fn update(state: &mut MinimalApp, message: Message) {
    let _ = state.apply(message);
}

fn view(state: &MinimalApp) -> Element<'_, Message> {
    column![
        text(state.value.to_string()).size(50),
        button("+").on_press(Message::Increment),
        button("-").on_press(Message::Decrement),
        button("Clear").on_press(Message::Clear),
    ]
    .padding(20)
    .into()
}

fn main() -> iced::Result {
    assert_invariant!(MINIMAL_CONTRACT_HOLDS, check_clear_resets_to_zero().is_ok());
    iced::application(MinimalApp::new, update, view)
        .title("Minimal Iced App")
        .run()
}
