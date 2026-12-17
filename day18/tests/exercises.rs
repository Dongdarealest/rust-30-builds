use day18::{labels_of, longest_label, Label, Note, Task};

fn task(title: &str, done: bool) -> Task {
    Task {
        title: title.to_string(),
        done,
    }
}

#[test]
#[ignore = "exercise: implement Label for Note, then remove #[ignore]"]
fn exercise_note_label() {
    let note = Note {
        text: "buy milk".to_string(),
    };
    assert_eq!(note.label(), "note: buy milk");
    assert_eq!(note.shout(), "NOTE: BUY MILK");
    assert_eq!(
        Note {
            text: String::new()
        }
        .label(),
        "note: "
    );
}

#[test]
#[ignore = "exercise: implement labels_of, then remove #[ignore]"]
fn exercise_labels_of() {
    let tasks = vec![task("a", false), task("b", true)];
    assert_eq!(labels_of(&tasks), vec!["[ ] a", "[x] b"]);
    assert_eq!(labels_of::<Task>(&[]), Vec::<String>::new());
    let notes = vec![Note {
        text: "hi".to_string(),
    }];
    assert_eq!(labels_of(&notes), vec!["note: hi"]);
}

#[test]
#[ignore = "exercise: implement longest_label, then remove #[ignore]"]
fn exercise_longest_label() {
    let tasks = vec![task("a", false), task("longer", false), task("b", true)];
    assert_eq!(longest_label(&tasks), Some("[ ] longer".to_string()));
    let tied = vec![task("aa", false), task("bb", false)];
    assert_eq!(longest_label(&tied), Some("[ ] aa".to_string()));
    assert_eq!(longest_label::<Task>(&[]), None);
}
