use leptos::ev;
use leptos::prelude::*;
use web_sys::{ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition};

struct NavLink {
    label: &'static str,
    href: &'static str,
    section: &'static str,
    key: &'static str,
}

const NAV_LINKS: [NavLink; 4] = [
    NavLink {
        label: "Home",
        href: "#home",
        section: "home",
        key: "F1",
    },
    NavLink {
        label: "About",
        href: "#about",
        section: "about",
        key: "F2",
    },
    NavLink {
        label: "Events",
        href: "#events",
        section: "events",
        key: "F3",
    },
    NavLink {
        label: "Join Us",
        href: "#join",
        section: "join",
        key: "F4",
    },
];

const SECTIONS: [&str; 9] = [
    "home",
    "about",
    "accomplishments",
    "mission",
    "activities",
    "events",
    "values",
    "join",
    "requirements",
];

fn scroll_to(id: &str) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Some(element) = document.get_element_by_id(id) else {
        return;
    };
    let mut options = ScrollIntoViewOptions::new();
    options.set_behavior(ScrollBehavior::Smooth);
    options.set_block(ScrollLogicalPosition::Start);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

fn current_section() -> usize {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return 0;
    };
    let mut current = 0;
    for (index, id) in SECTIONS.iter().enumerate() {
        if let Some(element) = document.get_element_by_id(id) {
            if element.get_bounding_client_rect().top() <= 150.0 {
                current = index;
            }
        }
    }
    current
}

#[component]
pub fn Nav() -> impl IntoView {
    let listener = window_event_listener(ev::keydown, move |event| {
        let key = event.key();
        if let Some(link) = NAV_LINKS.iter().find(|link| link.key == key) {
            event.prevent_default();
            scroll_to(link.section);
            return;
        }
        match key.as_str() {
            "ArrowDown" => {
                event.prevent_default();
                let target = (current_section() + 1).min(SECTIONS.len() - 1);
                scroll_to(SECTIONS[target]);
            }
            "ArrowUp" => {
                event.prevent_default();
                let target = current_section().saturating_sub(1);
                scroll_to(SECTIONS[target]);
            }
            _ => {}
        }
    });
    on_cleanup(move || drop(listener));

    view! {
        <nav class="navbar">
            <div class="container">
                <div class="nav-brand">"CSHS"</div>
                <ul class="nav-menu">
                    {NAV_LINKS
                        .iter()
                        .map(|link| {
                            view! {
                                <li>
                                    <a href=link.href attr:data-key=link.key title=link.key>
                                        {link.label}
                                    </a>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </nav>
    }
}
