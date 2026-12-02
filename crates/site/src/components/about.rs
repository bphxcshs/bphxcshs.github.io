use leptos::prelude::*;

#[component]
pub fn About() -> impl IntoView {
    view! {
        <section id="about" class="about-section">
            <div class="container section-panel">
                <h2>"What is CSHS?"</h2>
                <p>
                    "CSHS is the Computer Science Honor Society, a national organization that recognizes high school students who do well in computer science and want to do more with it. Chapters run coding events, outreach programs, and service projects."
                </p>
                <p>
                    "Members work on tech projects that affect the school and the surrounding community. Some of us are into programming, some into cybersecurity, and some just want to know how technology shapes the world. All of those are welcome."
                </p>
                <p>
                    "The BASIS Phoenix chapter started in August 2024. Ms. Yoo, our CS teacher, advises it. We try to teach inducted students more about computer science, what careers come out of it, and how it might affect their futures."
                </p>
            </div>
        </section>
    }
}
