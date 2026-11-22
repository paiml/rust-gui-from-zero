//! `iced-hello` — minimal "Hello, Iced!" window.
//!
//! **Provable contract:** `HELLO_GREETING_NON_EMPTY` — title and body strings
//! are non-empty (a blank window would fail QA).

use contracts::assert_invariant;
use iced::widget::{container, text};
use iced::Element;
use iced_demos::hello::{check_greeting_non_empty, BODY, TITLE};

fn update(_state: &mut (), (): ()) {}

fn view(_state: &()) -> Element<'_, ()> {
    container(text(BODY)).into()
}

fn main() -> iced::Result {
    assert_invariant!(HELLO_CONTRACT_HOLDS, check_greeting_non_empty().is_ok());
    iced::application(|| (), update, view).title(TITLE).run()
}
