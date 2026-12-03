use leptos::prelude::*;

#[component]
pub fn Hero() -> impl IntoView {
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
            </div>
        </div>
    }
}
