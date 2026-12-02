use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer id="exit" class="station station-exit footer">
            <div class="footer-grid">
                <div class="footer-mark">
                    <p class="footer-name">"BASIS Phoenix Computer Science Honor Society"</p>
                    <p class="footer-cshs">"CSHS"</p>
                </div>
                <nav class="footer-nav" aria-label="Stations">
                    <a href="#home" data-walk-to="home">"Arrival"</a>
                    <a href="#events" data-walk-to="events">"Events"</a>
                    <a href="#members" data-walk-to="members">"Members"</a>
                    <a href="#accomplishments" data-walk-to="accomplishments">"Accomplishments"</a>
                    <a href="#desk" data-walk-to="desk">"The desk"</a>
                </nav>
                <div class="footer-meta">
                    <p>"© 2024–2026 BASIS Phoenix Computer Science Honor Society"</p>
                    <p>"Advised by Ms. Yoo. Founded August 2024."</p>
                </div>
            </div>
        </footer>
    }
}
