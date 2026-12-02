use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="footer">
            <div class="wrap footer-grid">
                <div class="footer-mark">
                    <p class="footer-name">"BASIS Phoenix Computer Science Honor Society"</p>
                    <p class="footer-cshs">"CSHS"</p>
                </div>
                <nav class="footer-nav" aria-label="Sections">
                    <a href="#about">"About"</a>
                    <a href="#events">"Events"</a>
                    <a href="#members">"Members"</a>
                    <a href="#accomplishments">"Accomplishments"</a>
                    <a href="#join">"Join"</a>
                    <a href="#requirements">"Requirements"</a>
                </nav>
                <div class="footer-meta">
                    <p>"© 2024–2026 BASIS Phoenix Computer Science Honor Society"</p>
                    <p>"Advised by Ms. Yoo. Founded August 2024."</p>
                    <a href="#home">"Back to top"</a>
                </div>
            </div>
        </footer>
    }
}
