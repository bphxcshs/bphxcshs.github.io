#[derive(Clone, Copy)]
pub struct Accomplishment {
    pub tag: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub impact: &'static str,
}

pub const ACCOMPLISHMENTS: [Accomplishment; 7] = [
    Accomplishment {
        tag: "Development",
        title: "Built websites for local businesses and school clubs",
        summary: "Members built sites for a bakery, a cleaning service, and a cupcake shop, plus the Art Honor Society and this chapter site.",
        impact: "Sites delivered to actual organizations",
    },
    Accomplishment {
        tag: "School Event",
        title: r#"Ran the "Vampire Maze" room at the haunted house"#,
        summary: "We planned and ran the Vampire Maze room at the BASIS Phoenix Haunted House. That meant building the technical setup and working the room all night.",
        impact: "Ran the room from setup to close",
    },
    Accomplishment {
        tag: "Collaboration",
        title: "Ran a school CTF with the Cybersecurity Club",
        summary: "We worked with the Cybersecurity Club to run a school CTF. The goal was to get more students comfortable with problem solving and the basics of computer literacy.",
        impact: "Event run with another club",
    },
    Accomplishment {
        tag: "School Event",
        title: r#"Built a racing simulator for "Minute to Win-It""#,
        summary: "We ran the Minute to Win-It booth at Spring Fling with a racing simulator we built ourselves. It had a steering wheel, shifting, and custom code driving it.",
        impact: "A working simulator students could try",
    },
    Accomplishment {
        tag: "Outreach",
        title: "Started the Code to Empower chatbot",
        summary: "Members started building a tutoring chatbot for students who don't have easy access to extra academic help.",
        impact: "Project still in development",
    },
    Accomplishment {
        tag: "Competitive Prep",
        title: "Expanded USACO preparation",
        summary: "Meetings included USACO practice and training, and several members competed in Olympiad rounds.",
        impact: "More members competing in USACO",
    },
    Accomplishment {
        tag: "Initiative",
        title: "Planned the AI Literacy Bootcamp & Hackathon",
        summary: "A five-day program for Phoenix-area students ages 13 to 18. They'll learn how AI and machine learning work, use it on a community problem, and show the result at a demo day.",
        impact: "Launching in 2026-2027",
    },
];
