#[derive(Clone, Copy)]
pub struct Member {
    pub name: &'static str,
    pub role: &'static str,
    pub year: &'static str,
    pub image: &'static str,
    pub bio: &'static str,
}

pub const MEMBERS: [Member; 16] = [
    Member {
        name: "Surya",
        role: "President",
        year: "Junior",
        image: "images/members/surya.webp",
        bio: "Hi! I'm the President of Computer Science Honor Society. I made the game Duck Invasion at the 2024 Haunted House. I am excited to utilize Computer Science in helping my community.",
    },
    Member {
        name: "Deshna",
        role: "Vice President",
        year: "Junior",
        image: "images/members/deshna.webp",
        bio: "I'm Deshna, a junior. I am thrilled to be the Vice President of the Computer Science Honor Society, as it allows me to connect with like-minded peers and further deepen my knowledge while contributing to the growth of the tech community.",
    },
    Member {
        name: "Parag",
        role: "Secretary",
        year: "Sophomore",
        image: "images/members/parag.webp",
        bio: "I'm Parag, a sophomore. I'm thrilled to be the Secretary of CSHS and an avid computer scientist. I love helping other people out and sorting out the finances of CSHS.",
    },
    Member {
        name: "Siddarth",
        role: "Treasurer",
        year: "Sophomore",
        image: "images/members/siddarth.webp",
        bio: "I am the Treasurer of the Basis Phoenix Computer Science Honor Society, where I help manage chapter funds and support student-led events. I am passionate about Computer Science, enjoy logical thinking, and working with technology. I collaborate with members to coordinate ideas, share important updates, and make sure everyone is aligned while developing projects such as a website for the National Art Honor Society!",
    },
    Member {
        name: "Shreemahor",
        role: "Member",
        year: "Freshman",
        image: "images/members/shreemahor.webp",
        bio: "I'm very proud to be a part of CSHS. I helped code this website and NAHS's and designed the flyer for the CompSci course and chapter logo. I'm also passionate about coding with Gen AI. Additionally, I'm taking AP CompSci this year and do Graphic Design!",
    },
    Member {
        name: "Tarun",
        role: "Member",
        year: "Sophomore",
        image: "images/members/tarun.webp",
        bio: "I'm excited to be part of this honor society where I can be with like-minded peers and increase my skills. I contributed to the National Art Honor Society website by providing feedback with current designs and testing new ideas to make the website better.",
    },
    Member {
        name: "Dhruvika",
        role: "Member",
        year: "Freshman",
        image: "images/members/dhruvika.webp",
        bio: "I love being in The Computer Science Honor Society because I get to learn new things and apply my coding skills.",
    },
    Member {
        name: "Evan",
        role: "Member",
        year: "Freshman",
        image: "images/members/evan.webp",
        bio: "I am a student developer primarily focused on web development and embedded systems programming. I contributed to the website my team was building by working on the aesthetics and design elements.",
    },
    Member {
        name: "Ethan",
        role: "Member",
        year: "Freshman",
        image: "images/members/ethan.webp",
        bio: "Ethan is building his foundation in computer science and exploring web and software projects with the chapter this year.",
    },
    Member {
        name: "Sai",
        role: "Member",
        year: "Freshman",
        image: "images/members/sai.webp",
        bio: "Sai is an active CSHS member interested in coding, collaboration, and project-based learning.",
    },
    Member {
        name: "Arnav Bandi",
        role: "Member",
        year: "Freshman",
        image: "images/members/arnav_b.webp",
        bio: "Hello! I'm Arnav. I'm an enthusiastic coder, and I really like to play games like CS2, WoWS, WoT, Minecraft, and Subnautica. In my free time, I also play pickleball, and really like to bike.",
    },
    Member {
        name: "Aarav",
        role: "Member",
        year: "Junior",
        image: "images/members/aarav.webp",
        bio: "Hi, I'm Aarav Khanna! I'm a junior with a passion for Python development and free and open-source software. I first got into coding when solving online challenges and puzzles. I'm excited to use my skills to help the CSHS community grow!",
    },
    Member {
        name: "Arnav Chhabra",
        role: "Member",
        year: "Junior",
        image: "images/members/arnav_c.webp",
        bio: "Hi, I'm Arnav. I like F1, action movies, and a lot more cool things. I joined this society because it empowered me to make something bigger than me, and to be able to create code to help in so many situations.",
    },
    Member {
        name: "Shreshtha",
        role: "Member",
        year: "Freshman",
        image: "images/members/shreshth.webp",
        bio: "Shreshtha is an active CSHS member interested in coding, collaboration, and project-based learning.",
    },
    Member {
        name: "Tejas",
        role: "Member",
        year: "Sophomore",
        image: "images/members/tejas.webp",
        bio: "Hi, my name is Tejas. In my free time I like to play sports, listen to music, and play instruments. I additionally love helping people, which is why I joined this club, to make a difference in my community through skills I'm good at, one of those being coding.",
    },
    Member {
        name: "Jeremiah",
        role: "Member",
        year: "Sophomore",
        image: "images/members/jeremiah.webp",
        bio: "I'm Jeremiah, a sophomore. I'm thrilled to be a part of the Computer Science Honor Society, because it helps me to progress my skills in the field and connect with peers that have similar interests to mine.",
    },
];

#[derive(Clone, Copy)]
pub enum Size {
    Short,
    Medium,
    Tall,
}

#[derive(Clone, Copy)]
pub enum Tone {
    Paper,
    Sage,
    Mauve,
    Ink,
}

#[derive(Clone, Copy)]
pub enum Tile {
    Portrait { index: usize, size: Size },
    Stat {
        value: &'static str,
        label: &'static str,
        tone: Tone,
    },
    Note {
        heading: &'static str,
        body: &'static str,
        name: &'static str,
        role: &'static str,
        tone: Tone,
    },
}

use Size::{Medium, Short, Tall};
use Tile::{Note, Portrait, Stat};
use Tone::{Ink, Mauve, Paper, Sage};

pub const COLUMNS: [&[Tile]; 4] = [
    &[
        Portrait {
            index: 0,
            size: Tall,
        },
        Portrait {
            index: 1,
            size: Medium,
        },
        Portrait {
            index: 2,
            size: Short,
        },
        Note {
            heading: "Faculty advisor",
            body: "Ms. Yoo teaches computer science at BASIS Phoenix. She has advised the chapter since it started in August 2024.",
            name: "Ms. Yoo",
            role: "Advisor",
            tone: Sage,
        },
    ],
    &[
        Portrait {
            index: 3,
            size: Medium,
        },
        Note {
            heading: "From the chapter",
            body: "I like helping other people out and sorting out the finances of CSHS.",
            name: "Parag",
            role: "Secretary",
            tone: Mauve,
        },
        Portrait {
            index: 4,
            size: Short,
        },
        Portrait {
            index: 5,
            size: Tall,
        },
        Portrait {
            index: 6,
            size: Short,
        },
    ],
    &[
        Portrait {
            index: 7,
            size: Tall,
        },
        Portrait {
            index: 8,
            size: Medium,
        },
        Portrait {
            index: 9,
            size: Short,
        },
        Portrait {
            index: 10,
            size: Medium,
        },
        Stat {
            value: "16",
            label: "members on the roster this year",
            tone: Paper,
        },
    ],
    &[
        Portrait {
            index: 11,
            size: Short,
        },
        Portrait {
            index: 12,
            size: Medium,
        },
        Portrait {
            index: 13,
            size: Medium,
        },
        Portrait {
            index: 14,
            size: Tall,
        },
        Portrait {
            index: 15,
            size: Short,
        },
        Stat {
            value: "Aug 2024",
            label: "when the BASIS Phoenix chapter was founded",
            tone: Ink,
        },
    ],
];
