//! `iced-to-do` — in-memory to-do list.
//!
//! **Provable contract:** `TODO_NO_EMPTY_INSERT` — `AddTodo` rejects
//! blank/whitespace input, verified on startup.

use contracts::assert_invariant;
use iced::widget::{button, checkbox, column, row, text_input};
use iced::{Alignment, Element};
use iced_demos::todo::{check_no_empty_todo, Message, TodoList};

fn update(state: &mut TodoList, message: Message) {
    state.apply(message);
}

fn view(state: &TodoList) -> Element<'_, Message> {
    let input = text_input("New todo...", &state.new_todo)
        .on_input(Message::InputChanged)
        .on_submit(Message::AddTodo);
    let add_button = button("Add").on_press(Message::AddTodo);
    let todos = state
        .todos
        .iter()
        .enumerate()
        .fold(column![].spacing(10), |col, (i, todo)| {
            col.push(
                row![
                    checkbox(todo.completed)
                        .label(&todo.description)
                        .on_toggle(move |_| Message::ToggleTodo(i)),
                    button("Delete").on_press(Message::DeleteTodo(i))
                ]
                .spacing(20)
                .align_y(Alignment::Center),
            )
        });
    column![row![input, add_button].spacing(10), todos]
        .padding(20)
        .spacing(20)
        .into()
}

fn main() -> iced::Result {
    assert_invariant!(TODO_CONTRACT_HOLDS, check_no_empty_todo().is_ok());
    iced::application(TodoList::new, update, view)
        .title("Iced Todo List")
        .run()
}
