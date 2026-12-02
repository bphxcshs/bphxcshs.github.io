use leptos::prelude::*;

#[component]
pub fn Events() -> impl IntoView {
    view! {
        <section id="events" class="events-section">
            <div class="container section-panel">
                <div class="quote">
                    <p>
                        "\"Competition is always a fantastic thing, and the computer industry is intensely competitive\""
                    </p>
                    <cite>"- Bill Gates"</cite>
                </div>
                <div class="events-cta">
                    <p class="events-cta-text">
                        "The next event cycle starts soon. Want to work on it with us?"
                    </p>
                </div>
            </div>
        </section>
    }
}
