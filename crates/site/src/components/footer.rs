use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="footer">
            <div class="container">
                <p>"© 2024-2026 BASIS Phoenix Computer Science Honor Society"</p>
                <p>"Advised by Ms. Yoo | Founded August 2024"</p>
            </div>
        </footer>
    }
}
