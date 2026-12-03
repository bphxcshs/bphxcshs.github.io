use leptos::prelude::*;

use crate::model::languages::LANGUAGES;

#[component]
pub fn Hero() -> impl IntoView {
    let last = LANGUAGES[LANGUAGES.len() - 1];
    let closing = last
        .code
        .replace("Hello World!", "BASIS Phoenix Computer Science Honor Society");

    view! {
        <div class="arrival-grid">
            <div class="arrival-main">
                <p class="arrival-eyebrow mono">"BASIS Phoenix"</p>
                <h1 class="hero-name">
                    "Computer Science" <br /> <em>"Honor Society"</em>
                </h1>
                <p class="hero-lede">
                    "This site started as the chapter's 2024 final project and we've kept it going since. Walk through to see what the chapter has built, who's in it, and what we're working on next."
                </p>
                <p class="hero-closing">
                    <span class="mono">{last.name}</span>
                    <code>{closing}</code>
                </p>
            </div>
        </div>
    }
}
