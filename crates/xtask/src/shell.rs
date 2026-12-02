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
