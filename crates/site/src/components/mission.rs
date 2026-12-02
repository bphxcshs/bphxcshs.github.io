use leptos::prelude::*;

#[component]
pub fn Mission() -> impl IntoView {
    view! {
        <section id="mission" class="mission-section">
            <div class="container section-panel">
                <h2>"Our mission"</h2>
                <p>
                    "We want more students to get into computer science, do well in it, and use technology responsibly. Mentorship, outreach, and service projects are how we do that at school and in the larger community."
                </p>
            </div>
        </section>
    }
}
