use leptos::prelude::*;

use crate::model::accomplishments::ACCOMPLISHMENTS;

#[component]
pub fn Accomplishments() -> impl IntoView {
    view! {
        <section id="accomplishments" class="accomplishments">
            <div class="wrap">
                <header class="section-head">
                    <h2>"Key accomplishments"</h2>
                    <p>"Seven things the chapter ran, built, or kept going during the 2025–26 year."</p>
                </header>
                <ol class="ledger">
                    {ACCOMPLISHMENTS
                        .iter()
                        .map(|item| {
                            view! {
                                <li class="ledger-row">
                                    <p class="ledger-tag">{item.tag}</p>
                                    <h3>{item.title}</h3>
                                    <p class="ledger-summary">{item.summary}</p>
                                    <p class="ledger-impact">{item.impact}</p>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
            </div>
        </section>
    }
}
