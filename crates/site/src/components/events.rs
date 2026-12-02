use leptos::prelude::*;

use content::EVENTS;

#[component]
pub fn Events() -> impl IntoView {
    view! {
        <section id="events" class="events-section">
            <div class="container section-panel">
                <h2>"Events"</h2>
                <p class="events-lead">"What the chapter has run so far."</p>
                <div class="events-grid">
                    {EVENTS
                        .iter()
                        .map(|event| {
                            let href = format!("events/{}/", event.slug);
                            view! {
                                <a class="event-card" href=href>
                                    <p class="event-tag">{event.tag}</p>
                                    <h3>{event.name}</h3>
                                    <p class="event-summary">{event.summary}</p>
                                </a>
                            }
                        })
                        .collect_view()}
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
