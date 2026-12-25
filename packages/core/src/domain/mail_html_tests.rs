use super::*;

#[test]
fn encode_words_of_people() {
    let title = MailPart::Title("<script>\"Beans\" & 'milk'</script>".to_string());
    let link = MailLink::new("Open", "https://kilat.test/?a=1&b=\"x");
    let html = build_html("A < B", &[title, MailPart::Button(link)]);
    assert!(html.contains("<title>A &lt; B</title>"));
    assert!(html.contains("&lt;script&gt;&quot;Beans&quot; &amp; &#39;milk&#39;&lt;/script&gt;"));
    assert!(html.contains("?a=1&amp;b=&quot;x"));
    assert!(!html.contains("<script>"));
}

#[test]
fn write_rows_with_pictures() {
    let build_row = |picture: Option<&str>| MailRow {
        picture: picture.map(str::to_string),
        title: "Gift box".to_string(),
        text: "Finished".to_string(),
        action: MailLink::new("Plan it", "https://kilat.test/plan"),
    };
    let first = MailPart::FirstRow(build_row(Some("https://kilat.test/a")));
    let html = build_html("Beans", &[first, MailPart::Row(build_row(None))]);
    assert_eq!(html.matches("<img").count(), 1);
    assert_eq!(html.matches("Plan it</a>").count(), 2);
    assert_eq!(html.matches("class=\"main\"").count(), 1);
    assert!(html.contains("prefers-color-scheme: dark"));
    let cell = "bgcolor=\"#141414\" style=\"background:#141414;";
    assert_eq!(html.matches(cell).count(), 1);
    assert!(html.contains("mso-padding-alt:16px 20px;"));
}
