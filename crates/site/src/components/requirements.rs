use leptos::prelude::*;

#[component]
pub fn Requirements() -> impl IntoView {
    view! {
        <section id="requirements" class="requirements-section">
            <div class="container section-panel">
                <h2>"Membership requirements"</h2>
                <div class="requirements-content">
                    <p>"To join, students need to:"</p>
                    <ul>
                        <li>"Keep an overall GPA of at least 3.5."</li>
                        <li>
                            "Finish certifications or take part in other coding clubs or hackathons."
                        </li>
                        <li>
                            "Show you're serious about computer science, either through personal projects or by showing up to meetings."
                        </li>
                        <li>
                            "Give back by tutoring kids or doing other computer science outreach."
                        </li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
