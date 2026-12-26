use super::*;

fn build_video(name: &str, texts: &[&str]) -> CommentedVideo {
    let comments = texts.iter().enumerate().map(|(place, text)| VideoComment {
        link: format!("{name}-{place}"),
        text: (*text).to_string(),
    });
    CommentedVideo {
        link: name.to_string(),
        title: name.to_string(),
        comments: comments.collect(),
        ..CommentedVideo::default()
    }
}

fn build_all(videos: &[CommentedVideo]) -> Vec<QuestionPlace> {
    let numbers: Vec<usize> = (1..=20).collect();
    build_places(&numbers, videos, &mut HashSet::new())
}

#[test]
fn show_largest_place_first() {
    let long = "x".repeat(161);
    let videos = [
        build_video("one", &["Is it still good?"]),
        build_video("two", &["@Sam is it good?", &long, "How  fast\nis it?"]),
        build_video("three", &["Thanks @Sam, is it?"]),
    ];
    let places = build_all(&videos);
    let titles: Vec<&str> = places.iter().map(|place| place.title.as_str()).collect();
    assert_eq!(titles, ["two", "one", "three"]);
    assert_eq!(places[0].quote.as_deref(), Some("How fast is it?"));
    assert_eq!(places[0].comments, ["two-2", "two-0", "two-1"]);
    assert_eq!(places[2].quote, None, "A name must not show.");
}

#[test]
fn remove_lost_words() {
    let videos = [
        build_video("one", &["First?", "Second?"]),
        build_video("two", &["Third?"]),
        build_video("three", &["Fourth?"]),
    ];
    let question = BuyerQuestion {
        id: uuid::Uuid::nil(),
        topic: super::super::buyer_question::QuestionTopic {
            word: "beans".to_string(),
            country: "US".to_string(),
        },
        text: "Is it good?".to_string(),
        places: build_all(&videos),
        answer: None,
        seen_at: chrono::Utc::now(),
    };
    let open = ["one-1".to_string(), "two-0".to_string()];
    let question = question.remove_lost_comments(&open);
    assert_eq!(question.count_asks(), 2);
    let quotes: Vec<_> = question.places.iter().map(|place| &place.quote).collect();
    assert_eq!(quotes, [&None, &Some("Third?".to_string())]);
}
