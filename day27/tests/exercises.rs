use day27::{doc_summary, heading_slug, missing_sections, word_count};

#[test]
fn summaries_stay_short() {
    assert!(word_count("Build 1 real Rust CLI in 30 days") <= 15);
}

#[test]
fn exercise_doc_summary() {
    assert_eq!(doc_summary("Adds tasks.\n\nDetails follow."), "Adds tasks.");
    assert_eq!(doc_summary("\n  Lists tasks.  \n"), "Lists tasks.");
    assert_eq!(doc_summary(""), "");
}

#[test]
fn exercise_heading_slug() {
    assert_eq!(heading_slug("Stuck here?"), "stuck-here");
    assert_eq!(heading_slug("Install & Usage"), "install-usage");
    assert_eq!(heading_slug("  Day 30: Ship it!  "), "day-30-ship-it");
    assert_eq!(heading_slug(""), "");
}

#[test]
fn exercise_missing_sections() {
    assert_eq!(
        missing_sections("Install Usage Help License"),
        Vec::<&str>::new()
    );
    assert_eq!(
        missing_sections("Install only"),
        vec!["Usage", "Help", "License"]
    );
    assert_eq!(
        missing_sections(""),
        vec!["Install", "Usage", "Help", "License"]
    );
}
