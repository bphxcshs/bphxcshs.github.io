use leptos::prelude::*;

#[component]
pub fn Join() -> impl IntoView {
    view! {
        <section id="join" class="why-join-section">
            <div class="container section-panel">
                <h2>"Why join us?"</h2>
                <ul class="benefits-list">
                    <li>"Get recognized for what you do in computer science."</li>
                    <li>
                        "Meet other students who are into the same stuff, plus people already working in the field."
                    </li>
                    <li>"Work on real projects and compete in contests."</li>
                    <li>
                        "Pick up leadership experience that helps with college and job applications."
                    </li>
                </ul>
                <p class="cta-text">
                    "If you like technology and want to build things with other people who do too, join us next year."
                </p>
            </div>
        </section>
    }
}
