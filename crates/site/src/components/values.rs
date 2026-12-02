use leptos::prelude::*;

#[component]
pub fn Values() -> impl IntoView {
    view! {
        <section id="values" class="values-section">
            <div class="container section-panel">
                <h2>"Our values"</h2>
                <p>
                    "Most of what we do is collaborative. Members work on projects together and spend time on outreach, mentorship, and service outside of regular meetings."
                </p>
            </div>
        </section>
    }
}
