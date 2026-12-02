use leptos::prelude::*;

#[component]
pub fn Values() -> impl IntoView {
    view! {
        <section id="values" class="values">
            <div class="wrap values-grid">
                <div class="values-label">
                    <h2>"Our values"</h2>
                    <p>"Collaboration first."</p>
                </div>
                <p class="values-statement">
                    "Most of what we do is collaborative. Members work on projects together and spend time on outreach, mentorship, and service outside of regular meetings."
                </p>
            </div>
        </section>
    }
}
