use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use crate::model::languages::LANGUAGES;

#[component]
pub fn Hero() -> impl IntoView {
    let index = RwSignal::new(0usize);
    let typed = RwSignal::new(String::new());

    let rotation = set_interval_with_handle(
        move || index.update(|current| *current = (*current + 1) % LANGUAGES.len()),
        Duration::from_millis(3000),
    )
    .ok();
    on_cleanup(move || {
        if let Some(handle) = rotation {
            handle.clear();
        }
    });

    let typing_slot = Rc::new(RefCell::new(None::<IntervalHandle>));
    Effect::new(move |_| {
        if let Some(handle) = typing_slot.borrow_mut().take() {
            handle.clear();
        }
        let code = LANGUAGES[index.get()].code;
        let characters = Rc::new(code.chars().collect::<Vec<char>>());
        let cursor = Rc::new(RefCell::new(0usize));
        typed.set(String::new());
        let tick_characters = Rc::clone(&characters);
        let tick_cursor = Rc::clone(&cursor);
        let handle = set_interval_with_handle(
            move || {
                let mut cursor = tick_cursor.borrow_mut();
                if *cursor >= tick_characters.len() {
                    return;
                }
                *cursor += 1;
                typed.set(tick_characters.iter().take(*cursor).collect::<String>());
            },
            Duration::from_millis(40),
        )
        .ok();
        *typing_slot.borrow_mut() = handle;
    });

    view! {
        <section id="home" class="hero">
            <div class="hero-content">
                <h1 class="hero-title">"CSHS"</h1>
                <p class="hero-code" attr:aria-label=move || LANGUAGES[index.get()].name>
                    {move || typed.get()}
                </p>
                <p class="hero-description">
                    {move || LANGUAGES[index.get()].comment_start}
                    "This site started as BASIS Phoenix CSHS's 2024 final project and we've kept it going since. It's where we post what the chapter has built, the events we've run, and what we're working on next."
                    {move || LANGUAGES[index.get()].comment_end}
                </p>
            </div>
        </section>
    }
}
