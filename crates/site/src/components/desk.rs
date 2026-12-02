use leptos::prelude::*;

#[component]
pub fn Desk() -> impl IntoView {
    view! {
        <section id="desk" class="station station-desk">
            <div class="desk-grid">
                <div class="desk-thesis">
                    <p class="mono deck-kicker">"The desk. What we're here for."</p>
                    <p class="mission-statement">
                        "We want more students to get into computer science, do well in it, and use technology responsibly."
                    </p>
                    <p class="desk-values mono">
                        "Collaboration first. Members work on projects together and spend time on outreach, mentorship, and service outside of regular meetings."
                    </p>
                </div>

                <div class="desk-figures">
                    <div class="desk-figure">
                        <span class="figure-num">"3.5"</span>
                        <span class="figure-label mono">"minimum overall GPA, checked every year"</span>
                    </div>
                    <div class="desk-figure">
                        <span class="figure-num">"15"</span>
                        <span class="figure-label mono">"volunteer hours every year"</span>
                    </div>
                </div>

                <div class="desk-join">
                    <h2>"Why join us?"</h2>
                    <ul class="benefits">
                        <li>"Get recognized for what you do in computer science."</li>
                        <li>"Meet other students who are into the same stuff, plus people already working in the field."</li>
                        <li>"Work on real projects and compete in contests."</li>
                        <li>"Pick up leadership experience that helps with college and job applications."</li>
                    </ul>
                    <p class="join-close">
                        "If you like technology and want to build things with other people who do too, join us next year."
                    </p>
                </div>

                <div class="desk-requirements">
                    <p class="mono desk-req-kicker">"What it takes"</p>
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
                            <span>"Show you're serious about computer science, through personal projects or by showing up to meetings."</span>
                        </li>
                        <li>
                            <span class="requirement-mark" aria-hidden="true"></span>
                            <span>"Have over fifteen volunteer hours every year."</span>
                        </li>
                    </ul>
                </div>

                <div class="desk-strip">
                    <span class="desk-strip-item mono">"Academic excellence"</span>
                    <span class="desk-strip-item mono">"Community service"</span>
                    <span class="desk-strip-item mono">"Collaboration and innovation"</span>
                    <span class="desk-strip-item mono">"Leadership development"</span>
                </div>
            </div>
        </section>
    }
}
