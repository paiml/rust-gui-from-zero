//! `iced-button-counter` — single-button incrementing counter.
//!
//! **Provable contract:** `COUNTER_INCREMENT_MONOTONIC` — every Increment
//! raises the count by exactly 1, verified on startup.

use contracts::assert_invariant;
use iced::widget::{button, container, text, Column};
use iced::{Alignment, Element};
use iced_demos::counter::{check_increment_monotonic, Counter, Message};

fn update(state: &mut Counter, message: Message) {
    let _ = state.apply(message);
}

fn view(state: &Counter) -> Element<'_, Message> {
    let content = Column::new()
        .padding(20)
        .align_x(Alignment::Center)
        .push(button("Increment").on_press(Message::Increment))
        .push(text(format!("Count: {}", state.count)).size(24));

    container(content).into()
}

fn main() -> iced::Result {
    assert_invariant!(COUNTER_CONTRACT_HOLDS, check_increment_monotonic().is_ok());
    iced::application(Counter::new, update, view)
        .title("Button Counter")
        .run()
}
