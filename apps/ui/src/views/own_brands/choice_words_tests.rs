use super::*;
use serde_json::json;

fn build_choice(count: usize) -> BrandChoice {
    let build = |index: usize| {
        json!({
            "id": index.to_string(), "name": "Northbeam Coffee", "color": null,
            "posts": index * 3, "planned": index / 2, "lost_plans": index, "is_chosen": index == 0,
        })
    };
    let brands: Vec<_> = (0..count).map(build).collect();
    let answer = json!({
        "plan": "starter", "max": 1, "last_day": "January 24", "old_plan": "pro",
        "brands": brands,
    });
    serde_json::from_value(answer).unwrap()
}

#[test]
fn show_choice_line() {
    let line = "Starter has 1 brand. You keep all 3 until January 24";
    assert_eq!(format_choice_line(&build_choice(3)), line);
    let line = "Starter has 1 brand. You keep both until January 24";
    assert_eq!(format_choice_line(&build_choice(2)), line);
    let started = BrandChoice {
        last_day: None,
        old_plan: None,
        ..build_choice(2)
    };
    let line = "Starter has 1 brand. Choose the one that stays open";
    assert_eq!(format_choice_line(&started), line);
    assert_eq!(format_old_plan(&started), None);
}

#[test]
fn show_old_plan() {
    let show = |count| format_old_plan(&build_choice(count));
    assert_eq!(show(3).as_deref(), Some("Stay on Pro with all 3 brands"));
    assert_eq!(show(2).as_deref(), Some("Stay on Pro with both brands"));
}

#[test]
fn show_posts_of_brands() {
    let choice = build_choice(3);
    assert_eq!(format_brand_posts(&choice.brands[0]), "No posts yet");
    assert_eq!(format_brand_posts(&choice.brands[1]), "3 posts");
    assert_eq!(format_brand_posts(&choice.brands[2]), "6 posts, 1 planned");
    let loss = format_choice_loss(&choice, "2");
    let line = "1 planned post of the other brands will not go out";
    assert_eq!(loss.as_deref(), Some(line));
    assert_eq!(format_choice_loss(&build_choice(1), "0"), None);
    let wide = BrandChoice { max: 2, ..choice };
    assert_eq!(format_choice_loss(&wide, "0"), None);
}
