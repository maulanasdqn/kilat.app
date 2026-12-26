use chrono::Duration;

use super::*;

fn build_post(key: &str, days: i64) -> Post {
    let mut post = Post::build_test();
    post.product.image_key = Some(key.to_string());
    post.created_at = Utc::now() - Duration::days(days);
    post
}

fn build_subject(own: &[&str], site: &[&str]) -> BrandSubject {
    let mut subject = BrandSubject {
        pictures: own.iter().map(ToString::to_string).collect(),
        ..BrandSubject::default()
    };
    subject.words.text = "Our budget app".into();
    let rows = site.iter().map(|key| PostPicture {
        image_key: key.to_string(),
        image_url: Some(format!("https://cdn.example/{key}")),
    });
    subject.site_pictures = rows.collect();
    subject
}

fn list_keys(rows: &[PostPicture]) -> Vec<&str> {
    rows.iter().map(|row| row.image_key.as_str()).collect()
}

fn find_keys(wanted: &[Option<&str>], rows: &[PostPicture]) -> Vec<String> {
    let chosen = select_pictures(wanted, rows).into_iter().flatten();
    chosen.map(|row| row.image_key).collect()
}

#[test]
fn sort_unused_pictures_first() {
    let subject = build_subject(&["a", "b"], &["b", "c", "d"]);
    assert_eq!(list_keys(&subject.list_pictures(&[])), ["a", "b", "c", "d"]);
    let posts = [build_post("a", 1), build_post("c", 9), build_post("a", 30)];
    let rows = subject.list_pictures(&posts);
    assert_eq!(list_keys(&rows), ["b", "d", "c", "a"]);
}

#[test]
fn select_different_pictures() {
    let rows = build_subject(&["a", "b", "c"], &[]).list_pictures(&[]);
    assert_eq!(find_keys(&[None; 3], &rows), ["a", "b", "c"]);
    let wanted = [None, Some("a"), Some("lost")];
    assert_eq!(find_keys(&wanted, &rows), ["b", "a", "c"]);
    assert_eq!(find_keys(&[None; 5], &rows), ["a", "b", "c", "a", "b"]);
    assert!(find_keys(&[None; 2], &[]).is_empty());
}

#[test]
fn build_product_with_picture() {
    let mut subject = build_subject(&["own"], &["site"]);
    subject.words.price = "$4.99 a month".into();
    let rows = subject.list_pictures(&[]);
    let own = subject.build_product(&rows[0]).expect("The text is known.");
    assert_eq!(own.title, "Our budget app");
    assert_eq!(own.build_text(), "Price: $4.99 a month");
    assert_eq!(
        (own.image_key.as_deref(), own.image_url),
        (Some("own"), None)
    );
    let site = subject.build_product(&rows[1]).expect("The text is known.");
    assert_eq!(site.image_key, None);
    assert_eq!(site.image_url.as_deref(), Some("https://cdn.example/site"));
    subject.words.text.clear();
    assert_eq!(subject.build_product(&rows[0]), None);
}

#[test]
fn set_pictures_of_ideas() {
    let mut ideas = vec![BatchIdea::default(); 3];
    ideas[2].image_key = Some("a".into());
    let rows = build_subject(&["a", "b", "c"], &[]).list_pictures(&[]);
    set_batch_pictures(&mut ideas, &rows);
    let keys: Vec<&str> = ideas
        .iter()
        .filter_map(|row| row.image_key.as_deref())
        .collect();
    assert_eq!(keys, ["b", "c", "a"]);
}
