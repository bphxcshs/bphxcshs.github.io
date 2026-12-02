use content::EVENTS;
use leptos::prelude::*;

fn art_mark(slug: &str) -> &'static str {
    match slug {
        "firebytes" => "0xFF",
        "haunted-house" => "?",
        "school-ctf" => "{ }",
        "minute-to-win-it" => "00:60",
        _ => "//",
    }
}

#[component]
pub fn Events() -> impl IntoView {
    view! {
        <section id="events" class="events">
            <div class="events-pin">
                <div class="wrap">
                    <header class="section-head section-head--dark">
                        <h2>"Events"</h2>
                        <p>"Four events run so far. Scrolling here moves through them one by one."</p>
                    </header>
                </div>

                <div class="orbit" data-orbit>
                <div class="orbit-stage" data-orbit-stage>
                    <div class="orbit-ring" aria-hidden="true"></div>
                    <ul class="orbit-cards">
                        {EVENTS
                            .iter()
                            .enumerate()
                            .map(|(index, event)| {
                                let href = format!("events/{}/", event.slug);
                                let number = format!("{:02}", index + 1);
                                let mark = art_mark(event.slug);
                                view! {
                                    <li class="orbit-card" data-orbit-card data-index=index>
                                        <a class="event-card" href=href data-art=event.slug>
                                            <span class="event-art" aria-hidden="true">
                                                <span class="event-art-mark">{mark}</span>
                                            </span>
                                            <span class="event-body">
                                                <span class="event-topline">
                                                    <span class="event-tag">{event.tag}</span>
                                                    <span class="event-num">{number}</span>
                                                </span>
                                                <span class="event-name">{event.name}</span>
                                                <span class="event-summary">{event.summary}</span>
                                                <span class="event-facts">
                                                    {event
                                                        .facts
                                                        .iter()
                                                        .take(2)
                                                        .map(|(term, detail)| {
                                                            view! {
                                                                <span class="event-fact">
                                                                    <span class="event-fact-key">{*term}</span>
                                                                    <span>{*detail}</span>
                                                                </span>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </span>
                                            </span>
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </div>

                <div class="orbit-ui wrap" data-orbit-ui>
                    <button class="orbit-arrow" type="button" data-orbit-prev aria-label="Previous event">
                        <svg viewBox="0 0 24 24" aria-hidden="true">
                            <path d="M14.5 5 7.5 12l7 7" fill="none" stroke="currentColor" stroke-width="1.5" />
                        </svg>
                    </button>

                    <div class="orbit-readout">
                        <p class="orbit-count">
                            <span data-orbit-current>"01"</span>
                            <span aria-hidden="true">" / 04"</span>
                            <span class="visually-hidden">" of four"</span>
                        </p>
                        <p class="orbit-name" data-orbit-name>{EVENTS[0].name}</p>
                        <div class="orbit-ticks">
                            {EVENTS
                                .iter()
                                .enumerate()
                                .map(|(index, event)| {
                                    view! {
                                        <button
                                            type="button"
                                            class="orbit-tick"
                                            data-orbit-go=index
                                            aria-label=format!("Show event {}: {}", index + 1, event.name)
                                        ></button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>

                    <button class="orbit-arrow" type="button" data-orbit-next aria-label="Next event">
                        <svg viewBox="0 0 24 24" aria-hidden="true">
                            <path d="M9.5 5l7 7-7 7" fill="none" stroke="currentColor" stroke-width="1.5" />
                        </svg>
                    </button>
                </div>
            </div>
        </div>
        </section>
    }
}
