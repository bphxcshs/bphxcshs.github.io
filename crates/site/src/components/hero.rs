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
        <section id="home" class="station station-arrival">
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

                <aside class="arrival-side">
                    <p class="arrival-side-title">"What is CSHS?"</p>
                    <p class="arrival-side-body">
                        "CSHS is the Computer Science Honor Society. Chapters run coding events, outreach programs, and service projects. Ours started in August 2024, advised by Ms. Yoo, and some of us are into programming, some into cybersecurity, and some just want to know how technology shapes the world."
                    </p>
                    <dl class="hero-meta">
                        <div>
                            <dt>"Founded"</dt>
                            <dd>"Aug 2024"</dd>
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
                            <dt>"Events"</dt>
                            <dd>{EVENTS.len()}</dd>
                        </div>
                    </dl>
                    <p class="arrival-hint mono">"Scroll to walk. The ground moves with you."</p>
                </aside>
            </div>
        </section>
    }
}
