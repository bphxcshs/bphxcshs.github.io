use std::fmt::Write as _;

use content::{Block, Event};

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

pub fn index_html() -> String {
    r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<link rel="icon" href="favicon.svg" type="image/svg+xml" />
<meta name="description" content="BASIS Phoenix Computer Science Honor Society" />
<title>CSHS | Basis Phoenix</title>
</head>
<body>
<noscript>This site requires JavaScript.</noscript>
<script type="module">
  import init from "./pkg/site.js";
  init().catch(console.error);
</script>
</body>
</html>
"#
    .to_string()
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
</head>
<body>
<noscript>This site requires JavaScript.</noscript>
<script type="module">
  import init from "/pkg/site.js";
  init().catch(console.error);
</script>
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
</head>
<body>
<header>
<a href="../../index.html">BASIS Phoenix CSHS</a>
</header>
<main>
<p><a href="../../index.html#events">All events</a></p>
<h1>{}</h1>
<p>{}</p>
"#,
        escape(event.summary),
        escape(event.name),
        escape(event.title),
        escape(event.tag),
    );

    for paragraph in event.intro {
        let _ = writeln!(html, "<p>{}</p>", escape(paragraph));
    }

    html.push_str("<dl>\n");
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
                html.push_str("<div>\n");
                for card in *items {
                    let _ = write!(
                        html,
                        "<article><h3>{}</h3><p>{}</p></article>\n",
                        escape(card.title),
                        escape(card.body)
                    );
                }
                html.push_str("</div>\n");
            }
        }
    }

    html.push_str(
        r#"<p><a href="../../index.html#events">Back to all events</a></p>
</main>
<footer>
<p>&copy; 2024-2026 BASIS Phoenix Computer Science Honor Society</p>
<p>Advised by Ms. Yoo | Founded August 2024</p>
</footer>
</body>
</html>
"#,
    );

    html
}
