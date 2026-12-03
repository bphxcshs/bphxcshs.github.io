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
                <section id="home" class="vzone vzone-a">
                    <Hero />
                </section>
                <div class="corridor-spacer" data-corridor-spacer></div>
                <section class="vzone vzone-b">
                    <Hero />
                </section>
                <div class="corridor-track" id="track">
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
