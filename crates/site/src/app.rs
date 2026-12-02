use leptos::prelude::*;

use crate::components::accomplishments::Accomplishments;
use crate::components::desk::Desk;
use crate::components::events::Events;
use crate::components::footer::Footer;
use crate::components::hero::Hero;
use crate::components::members::Members;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <div id="site" class="site">
            <main>
                <div class="corridor-spacer" aria-hidden="true"></div>
                <div class="corridor-track" id="track">
                    <Hero />
                    <Events />
                    <Members />
                    <Accomplishments />
                    <Desk />
                    <Footer />
                </div>
            </main>
        </div>
    }
}
