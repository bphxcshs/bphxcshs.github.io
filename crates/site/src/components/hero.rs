use content::EVENTS;
use leptos::prelude::*;

use crate::model::languages::LANGUAGES;
use crate::model::members::MEMBERS;

#[component]
pub fn Hero() -> impl IntoView {
    let last = LANGUAGES[LANGUAGES.len() - 1];
    let closing = last
        .code
        .replace("Hello World!", "BASIS Phoenix Computer Science Honor Society");

    view! {
        <section id="home" class="hero">
            <div class="wrap hero-inner">
                <div class="hero-main">
                    <h1 class="hero-title">
                        <span class="hero-place">"BASIS Phoenix"</span>
                        <span class="hero-name">
                            "Computer Science" <br /> <em>"Honor Society"</em>
                        </span>
                    </h1>
                    <p class="hero-lede">
                        "This site started as the chapter's 2024 final project and we've kept it going since. It's where we post what the chapter has built, the events we've run, and what we're working on next."
                    </p>
                    <p class="hero-closing">
                        <span class="mono">{last.name}</span>
                        <code>{closing}</code>
                    </p>
                </div>
            </div>

            <div class="wrap">
                <dl class="hero-meta">
                    <div>
                        <dt>"Founded"</dt>
                        <dd>"August 2024"</dd>
                    </div>
                    <div>
                        <dt>"Advisor"</dt>
                        <dd>"Ms. Yoo"</dd>
                    </div>
                    <div>
                        <dt>"Members"</dt>
                        <dd>{MEMBERS.len()}</dd>
                    </div>
                    <div>
                        <dt>"Events run"</dt>
                        <dd>{EVENTS.len()}</dd>
                    </div>
                </dl>
            </div>
        </section>
    }
}
