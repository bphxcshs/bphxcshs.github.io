use leptos::prelude::*;

use crate::assets;
use crate::components::accomplishments::Accomplishments;
use crate::components::desk::Desk;
use crate::components::events::Events;
use crate::components::footer::Footer;
use crate::components::hero::Hero;
use crate::components::members::Members;

#[component]
pub fn App() -> impl IntoView {
    // Inject embedded CSS and JS on mount
    Effect::new(move |_| {
        let (js, css) = assets::get_assets();

        // Inject CSS into <head>
        let style = document().create_element("style").unwrap();
        style.set_text_content(Some(css));
        document().head().unwrap().append_child(&style).unwrap();

        // Inject JS at end of <body>
        let script = document().create_element("script").unwrap();
        script.set_text_content(Some(js));
        document().body().unwrap().append_child(&script).unwrap();
    });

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
