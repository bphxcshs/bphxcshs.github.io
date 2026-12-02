use leptos::prelude::*;

use crate::model::accomplishments::ACCOMPLISHMENTS;

#[component]
pub fn Accomplishments() -> impl IntoView {
    view! {
        <section id="accomplishments" class="accomplishments-section">
            <div class="container section-panel">
                <h2>"Key accomplishments"</h2>
                <p class="accomplishments-lead">"What the chapter has run and built so far."</p>
                <div class="accomplishments-grid">
                    {ACCOMPLISHMENTS
                        .iter()
                        .map(|item| {
                            view! {
                                <div class="accomplishment-card">
                                    <p class="accomplishment-tag">{item.tag}</p>
                                    <h3>{item.title}</h3>
                                    <p class="accomplishment-summary">{item.summary}</p>
                                    <dl class="accomplishment-meta">
                                        <div>
                                            <dt>"Impact"</dt>
                                            <dd>{item.impact}</dd>
                                        </div>
                                    </dl>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}
