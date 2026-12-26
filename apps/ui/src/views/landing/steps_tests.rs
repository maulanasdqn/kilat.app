use super::*;

#[test]
fn show_honest_steps() {
    for is_writer_open in [false, true] {
        let (title, steps) = list_steps(is_writer_open);
        assert!(!title.contains("work"), "{title}");
        let has_examples = steps.iter().all(|step| step.example.is_some());
        assert_eq!(has_examples, is_writer_open);
    }
}
