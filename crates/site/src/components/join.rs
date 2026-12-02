use leptos::prelude::*;

#[component]
pub fn Join() -> impl IntoView {
    view! {
        <section id="join" class="join">
            <div class="wrap join-grid">
                <div class="join-main">
                    <header class="section-head">
                        <h2>"Why join us?"</h2>
                        <p>"Open to students who want to build things with other people who like building things."</p>
                    </header>
                    <ul class="benefits">
                        <li>"Get recognized for what you do in computer science."</li>
                        <li>
                            "Meet other students who are into the same stuff, plus people already working in the field."
                        </li>
                        <li>"Work on real projects and compete in contests."</li>
                        <li>"Pick up leadership experience that helps with college and job applications."</li>
                    </ul>
                    <p class="join-close">
                        "If you like technology and want to build things with other people who do too, join us next year."
                    </p>
                </div>
                <div class="join-side">
                    <p class="join-side-title">"What it takes"</p>
                    <p>
                        "Membership is open to students who keep up their grades, show up, and put in the hours. The full list is below."
                    </p>
                    <a class="join-link" href="#requirements">
                        "Read the requirements"
                        <svg viewBox="0 0 24 24" aria-hidden="true">
                            <path d="M5 12h14M13 6l6 6-6 6" fill="none" stroke="currentColor" stroke-width="1.5" />
                        </svg>
                    </a>
                </div>
            </div>
        </section>
    }
}
