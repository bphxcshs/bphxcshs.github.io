use leptos::prelude::*;

use crate::model::accomplishments::ACCOMPLISHMENTS;

#[component]
pub fn Accomplishments() -> impl IntoView {
    view! {
        <section id="accomplishments" class="station station-ledger">
            <div class="ledger-head wrap">
                <p class="mono deck-kicker">"Key accomplishments. What the chapter ran, built, or kept going in 2025–26."</p>
            </div>

            <ol class="ledger-line">
                {ACCOMPLISHMENTS
                    .iter()
                    .enumerate()
                    .map(|(index, item)| {
                        let number = format!("{:02}", index + 1);
                        view! {
                            <li class="ledger-entry">
                                <span class="ledger-index" aria-hidden="true">{number}</span>
                                <div class="ledger-card">
                                    <p class="ledger-tag mono">{item.tag}</p>
                                    <h3>{item.title}</h3>
                                    <p class="ledger-summary">{item.summary}</p>
                                    <p class="ledger-impact mono">{item.impact}</p>
                                </div>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </section>
    }
}
