use std::fmt::Write as _;

use content::languages::LANGUAGES;
use content::{Block, Event};

const FONT_LINKS: &str = r#"<link rel="preconnect" href="https://fonts.googleapis.com" />
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
<link href="https://fonts.googleapis.com/css2?family=Newsreader:ital,opsz,wght@0,6..72,300..600;1,6..72,300..500&family=Sometype+Mono:ital,wght@0,400;0,500;0,600;1,400&display=swap" rel="stylesheet" />"#;

const INTRO_BOOT: &str = r#"<script>
if (!window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
  document.documentElement.classList.add("intro-pending");
  window.__introFallback = setTimeout(function () {
    document.documentElement.classList.remove("intro-pending");
    document.documentElement.classList.add("intro-done");
  }, 15000);
}
</script>"#;

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn json_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

fn intro_html() -> String {
    let phrase = "BASIS Phoenix Computer Science Honor Society";
    let needle = "Hello World!";
    let items: Vec<String> = LANGUAGES
        .iter()
        .map(|language| {
            /* split the hello-world around the phrase so the page can keep
               the phrase fixed and swap only the surrounding syntax */
            let (pre, post) = match language.code.find(needle) {
                Some(i) => (&language.code[..i], &language.code[i + needle.len()..]),
                None => ("", ""),
            };
            format!(
                r#"{{"name":"{name}","pre":"{pre}","post":"{post}"}}"#,
                name = json_escape(language.name),
                pre = json_escape(pre),
                post = json_escape(post),
            )
        })
        .collect();

    format!(
        r#"<div id="intro" class="intro" aria-hidden="true">
<script type="application/json" id="intro-data">[{items}]</script>
<p class="intro-line"><code id="intro-code"><span class="intro-pre" id="intro-pre"></span><span class="intro-phrase">{phrase}</span><span class="intro-post" id="intro-post"></span></code></p>
</div>
"#,
        items = items.join(","),
        phrase = phrase,
    )
}

fn asset_version() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn index_html() -> String {
    let mut html = String::new();
    let v = asset_version();
    let _ = write!(
        html,
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<link rel="icon" href="favicon.svg" type="image/svg+xml" />
<meta name="description" content="BASIS Phoenix Computer Science Honor Society" />
<title>CSHS | Basis Phoenix</title>
{FONT_LINKS}
<link rel="stylesheet" href="style.css?v={v}" />
{INTRO_BOOT}
</head>
<body class="home">
<canvas id="ground" aria-hidden="true"></canvas>
<noscript>This site requires JavaScript.</noscript>
{intro}
<div class="walk-ruler" id="walk-ruler" aria-hidden="true">
<span class="walk-ruler-pos" id="walk-pos">01 / 06</span>
<span class="walk-ruler-name" id="walk-name">Arrival</span>
<span class="walk-ruler-line"><i id="walk-line"></i></span>
</div>
    <script src="vendor/gsap.min.js?v={v}" defer></script>
    <script src="vendor/ScrollTrigger.min.js?v={v}" defer></script>
<script type="module">
  import init from "./pkg/site.js?v={v}";
  init({{ module_or_path: "./pkg/site_bg.wasm?v={v}" }}).catch(console.error);
</script>
<script src="main.js?v={v}" defer></script>
</body>
</html>
"#,
        intro = intro_html(),
    );
    html
}

pub fn not_found_html() -> String {
    r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<link rel="icon" href="/favicon.svg" type="image/svg+xml" />
<meta name="description" content="BASIS Phoenix Computer Science Honor Society" />
<title>CSHS | Basis Phoenix</title>
<link rel="stylesheet" href="/style.css" />
</head>
<body class="event-body">
<header class="site-head">
<a href="/index.html">BASIS Phoenix CSHS</a>
</header>
<main class="event-page">
<h1>That page isn't here</h1>
<p><a href="/index.html">Back to the chapter site</a></p>
</main>
<footer class="site-foot">
<p>&copy; 2024-2026 BASIS Phoenix Computer Science Honor Society</p>
</footer>
</body>
</html>
"#
    .to_string()
}

pub fn event_html(event: &Event) -> String {
    let mut html = String::new();

    let _ = write!(
        html,
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<link rel="icon" href="../../favicon.svg" type="image/svg+xml" />
<meta name="description" content="{}" />
<title>{} | BASIS Phoenix CSHS</title>
<link rel="stylesheet" href="../../style.css?v=2" />
</head>
<body class="event-body">
<header class="site-head">
<a href="../../index.html">BASIS Phoenix CSHS</a>
</header>
<main class="event-page">
<p class="event-back"><a href="../../index.html#events">All events</a></p>
<p class="event-kicker">{}</p>
<h1>{}</h1>
"#,
        escape(event.summary),
        escape(event.name),
        escape(event.tag),
        escape(event.title),
    );

    for paragraph in event.intro {
        let _ = writeln!(html, "<p class=\"event-intro\">{}</p>", escape(paragraph));
    }

    html.push_str("<dl class=\"event-facts\">\n");
    for (term, detail) in event.facts {
        let _ = writeln!(
            html,
            "<div><dt>{}</dt><dd>{}</dd></div>",
            escape(term),
            escape(detail)
        );
    }
    html.push_str("</dl>\n");

    for block in event.blocks {
        match block {
            Block::Text { heading, body } => {
                let _ = writeln!(html, "<h2>{}</h2>", escape(heading));
                for paragraph in *body {
                    let _ = writeln!(html, "<p>{}</p>", escape(paragraph));
                }
            }
            Block::List { heading, items } => {
                let _ = writeln!(html, "<h2>{}</h2>", escape(heading));
                html.push_str("<ul>\n");
                for item in *items {
                    let _ = writeln!(html, "<li>{}</li>", escape(item));
                }
                html.push_str("</ul>\n");
            }
            Block::Cards { heading, items } => {
                let _ = writeln!(html, "<h2>{}</h2>", escape(heading));
                html.push_str("<div class=\"event-card-grid\">\n");
                for card in *items {
                    let _ = writeln!(
                        html,
                        "<article><h3>{}</h3><p>{}</p></article>",
                        escape(card.title),
                        escape(card.body)
                    );
                }
                html.push_str("</div>\n");
            }
        }
    }

    html.push_str(
        r#"<p class="event-back"><a href="../../index.html#events">Back to all events</a></p>
</main>
<footer class="site-foot">
<p>&copy; 2024-2026 BASIS Phoenix Computer Science Honor Society</p>
<p>Advised by Ms. Yoo | Founded August 2024</p>
</footer>
</body>
</html>
"#,
    );

    html
}
