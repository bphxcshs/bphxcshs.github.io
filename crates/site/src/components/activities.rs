use leptos::prelude::*;

#[component]
pub fn Activities() -> impl IntoView {
    view! {
        <section id="activities" class="what-we-do-section">
            <div class="container section-panel">
                <h2>"What we do"</h2>
                <div class="activities-grid">
                    <div class="activity-card">
                        <h3>"Academic excellence"</h3>
                        <p>"We share resources for students who want to go further in computer science."</p>
                    </div>
                    <div class="activity-card">
                        <h3>"Community service"</h3>
                        <p>
                            "We do service projects and volunteering around the community. It's also how a lot of people first hear about the chapter."
                        </p>
                    </div>
                    <div class="activity-card">
                        <h3>"Collaboration & innovation"</h3>
                        <p>
                            "Members work on projects together, enter hackathons, and build up their programming skills along the way."
                        </p>
                    </div>
                    <div class="activity-card">
                        <h3>"Leadership development"</h3>
                        <p>
                            "Members take on leadership roles, mentor other students, and help grow the tech community at school."
                        </p>
                    </div>
                </div>
            </div>
        </section>
    }
}
