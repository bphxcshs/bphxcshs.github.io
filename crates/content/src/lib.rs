pub mod languages;

pub struct Card {
    pub title: &'static str,
    pub body: &'static str,
}

pub enum Block {
    Text {
        heading: &'static str,
        body: &'static [&'static str],
    },
    List {
        heading: &'static str,
        items: &'static [&'static str],
    },
    Cards {
        heading: &'static str,
        items: &'static [Card],
    },
}

pub struct Event {
    pub slug: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub tag: &'static str,
    pub summary: &'static str,
    pub intro: &'static [&'static str],
    pub facts: &'static [(&'static str, &'static str)],
    pub blocks: &'static [Block],
}

pub const EVENTS: [Event; 4] = [
    Event {
        slug: "firebytes",
        name: "Firebytes",
        title: "Firebytes",
        tag: "Hackathon",
        summary: "A one-day AI hackathon at Heritage HQ, where teams built projects around community problems.",
        intro: &[
            "Firebytes ran on November 21, 2026 at Heritage HQ in Phoenix. More than 60 people came out, and teams spent the day building AI projects around problems in their community.",
            "Each team collected and labeled its own data, trained a model, and built it into something they could demo. No prior experience was needed, and chapter members were around when a model refused to cooperate.",
        ],
        facts: &[
            ("Date", "November 21, 2026"),
            ("Venue", "Heritage HQ, Phoenix"),
            ("Attended", "60+"),
            ("Ages", "13-18"),
            ("Teams", "Up to 4"),
            ("Cost", "Free"),
        ],
        blocks: &[
            Block::Text {
                heading: "How it ran",
                body: &[
                    "Each team picked a community problem, collected and labeled its own data, then trained a model and built it into something they could demo. The tracks came from problems Phoenix residents actually have, not from a textbook exercise.",
                ],
            },
            Block::Cards {
                heading: "Problem tracks",
                items: &[
                    Card {
                        title: "Environmental monitoring",
                        body: "Build a model that spots or predicts environmental patterns from sensor data the team collects locally.",
                    },
                    Card {
                        title: "Community resources",
                        body: "Use AI to organize or recommend local services for Phoenix residents who need them.",
                    },
                    Card {
                        title: "Accessibility in public spaces",
                        body: "Find accessibility barriers in places people use every day, then build something that reduces them.",
                    },
                    Card {
                        title: "Audio and communication",
                        body: "Work with speech and language models that help nonverbal users or get past communication barriers.",
                    },
                ],
            },
            Block::List {
                heading: "What teams left with",
                items: &[
                    "A working understanding of how AI and machine learning work",
                    "Their own labeled dataset, collected and cleaned at the event",
                    "A trained model built into a working project",
                    "A documented project on GitHub",
                ],
            },
            Block::Text {
                heading: "Prizes",
                body: &[
                    "Teams of up to four competed for cash and hardware prizes. Every team published a documented project to GitHub.",
                ],
            },
        ],
    },
    Event {
        slug: "haunted-house",
        name: "Haunted House",
        title: "The Vampire Maze at the haunted house",
        tag: "School event",
        summary: "We built the Vampire Maze room for the BASIS Phoenix haunted house and ran it through the night.",
        intro: &[
            "The chapter took one room of the BASIS Phoenix haunted house and turned it into the Vampire Maze. Members designed the room, built the setup, and stayed to run it while people came through.",
        ],
        facts: &[
            ("Room", "Vampire Maze"),
            ("Chapter role", "Design, build, and run"),
            ("Season", "2025-2026"),
        ],
        blocks: &[Block::Text {
            heading: "What it took",
            body: &[
                "A room that scares people has to work every time, for hours, with no one backstage to fix it. Most of the work went into that: testing the setup, timing the scares, and making the path clear enough that people kept moving.",
                "Members split the night into shifts so the room stayed staffed from open to close.",
            ],
        }],
    },
    Event {
        slug: "school-ctf",
        name: "School CTF",
        title: "School CTF with the Cybersecurity Club",
        tag: "Collaboration",
        summary: "We co-ran a school capture-the-flag event with the Cybersecurity Club.",
        intro: &[
            "We ran a capture-the-flag event at school with the Cybersecurity Club. Teams worked through security puzzles, and the point was less about winning than getting more students comfortable with problem solving and the basics of how computers work.",
        ],
        facts: &[
            ("Partner", "Cybersecurity Club"),
            ("Format", "Capture the flag"),
            ("Focus", "Problem solving and computer literacy"),
        ],
        blocks: &[Block::Text {
            heading: "How it ran",
            body: &[
                "Challenges ranged from simple to genuinely hard, so a team that had never done a CTF could still solve something in the first hour. Members wrote and tested the challenges before the event and walked teams through the ones they got stuck on.",
            ],
        }],
    },
    Event {
        slug: "minute-to-win-it",
        name: "Minute to Win-It",
        title: "Minute to Win-It: the racing simulator",
        tag: "School event",
        summary: "We built a racing simulator and ran it as a booth at Spring Fling.",
        intro: &[
            "For Spring Fling, we built a racing simulator and ran it as the Minute to Win-It booth. Students raced each other, and the fastest time on the board at the end of the night took the prize.",
        ],
        facts: &[
            ("Event", "Spring Fling"),
            ("Booth", "Minute to Win-It"),
            ("Build", "Racing simulator with wheel and shifter"),
        ],
        blocks: &[Block::Text {
            heading: "The build",
            body: &[
                "The simulator used a steering wheel and a shifter, with custom code running the race and keeping the leaderboard. Members built it before the event and kept it running all night.",
            ],
        }],
    },
];
