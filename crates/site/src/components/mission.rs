use leptos::prelude::*;

#[component]
pub fn Mission() -> impl IntoView {
    view! {
        <section id="mission" class="mission">
            <div class="wrap">
                <header class="section-head">
                    <h2>"Our mission"</h2>
                    <p>"Why the chapter exists, in one sentence."</p>
                </header>
                <p class="mission-statement">
                    "We want more students to get into computer science, do well in it, and use technology responsibly."
                </p>
                <p class="mission-body">
                    "Mentorship, outreach, and service projects are how we do that at school and in the larger community."
                </p>
            </div>
        </section>
    }
}
