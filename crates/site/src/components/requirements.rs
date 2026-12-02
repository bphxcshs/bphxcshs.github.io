use leptos::prelude::*;

#[component]
pub fn Requirements() -> impl IntoView {
    view! {
        <section id="requirements" class="requirements">
            <div class="wrap">
                <header class="section-head">
                    <h2>"Membership requirements"</h2>
                    <p>"Four conditions, checked every year."</p>
                </header>
                <div class="requirements-grid">
                    <p class="requirements-intro">"To join, students need to:"</p>
                    <ul class="requirements-list">
                        <li>
                            <span class="requirement-mark" aria-hidden="true"></span>
                            <span>"Keep an overall GPA of at least 3.5."</span>
                        </li>
                        <li>
                            <span class="requirement-mark" aria-hidden="true"></span>
                            <span>"Finish certifications or take part in other coding clubs or hackathons."</span>
                        </li>
                        <li>
                            <span class="requirement-mark" aria-hidden="true"></span>
                            <span>
                                "Show you're serious about computer science, either through personal projects or by showing up to meetings."
                            </span>
                        </li>
                        <li>
                            <span class="requirement-mark" aria-hidden="true"></span>
                            <span>"Have over fifteen volunteer hours every year."</span>
                        </li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
