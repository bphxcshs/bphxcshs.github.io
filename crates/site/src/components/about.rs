use leptos::prelude::*;

#[component]
pub fn About() -> impl IntoView {
    view! {
        <section id="about" class="about">
            <div class="wrap">
                <header class="section-head">
                    <h2>"What is CSHS?"</h2>
                    <p>"A national honor society for students who do well in computer science and want to do more with it."</p>
                </header>
                <div class="about-grid">
                    <p class="about-lead">
                        "CSHS is the Computer Science Honor Society. Chapters run coding events, outreach programs, and service projects, and members work on tech that affects the school and the surrounding community. Some of us are into programming, some into cybersecurity, and some just want to know how technology shapes the world. All of those are welcome."
                    </p>
                    <div class="about-aside">
                        <p>
                            "The BASIS Phoenix chapter started in August 2024. Ms. Yoo, our CS teacher, advises it."
                        </p>
                        <p>
                            "We try to teach inducted students more about computer science, what careers come out of it, and how it might affect their futures."
                        </p>
                    </div>
                </div>
            </div>
        </section>
    }
}
