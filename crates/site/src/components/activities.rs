use leptos::prelude::*;

#[component]
pub fn Activities() -> impl IntoView {
    view! {
        <section id="activities" class="activities">
            <div class="wrap">
                <header class="section-head">
                    <h2>"What we do"</h2>
                    <p>"Meetings, projects, and the parts of the chapter that happen outside the meeting room."</p>
                </header>
                <div class="activity-grid">
                    <article class="activity">
                        <h3>"Academic excellence"</h3>
                        <p>"We share resources for students who want to go further in computer science."</p>
                    </article>
                    <article class="activity">
                        <h3>"Community service"</h3>
                        <p>
                            "We do service projects and volunteering around the community. It's also how a lot of people first hear about the chapter."
                        </p>
                    </article>
                    <article class="activity">
                        <h3>"Collaboration and innovation"</h3>
                        <p>
                            "Members work on projects together, enter hackathons, and build up their programming skills along the way."
                        </p>
                    </article>
                    <article class="activity">
                        <h3>"Leadership development"</h3>
                        <p>
                            "Members take on leadership roles, mentor other students, and help grow the tech community at school."
                        </p>
                    </article>
                </div>
            </div>
        </section>
    }
}
