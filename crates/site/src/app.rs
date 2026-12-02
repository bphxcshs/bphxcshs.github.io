use leptos::prelude::*;

use crate::components::about::About;
use crate::components::accomplishments::Accomplishments;
use crate::components::activities::Activities;
use crate::components::events::Events;
use crate::components::footer::Footer;
use crate::components::hero::Hero;
use crate::components::join::Join;
use crate::components::members::Members;
use crate::components::mission::Mission;
use crate::components::requirements::Requirements;
use crate::components::values::Values;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <div id="site" class="site">
            <main>
                <Hero />
                <About />
                <Events />
                <Members />
                <Accomplishments />
                <Activities />
                <Mission />
                <Values />
                <Join />
                <Requirements />
            </main>
            <Footer />
        </div>
    }
}
