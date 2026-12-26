use super::*;

const HOUSE: &str = "https://cdn.example/house.jpg?v=1";
const CUP: &str = "https://cdn.example/cup.jpg?v=1";

fn build_product() -> PostProduct {
    PostProduct {
        title: "House Blend".into(),
        image_url: Some(HOUSE.into()),
        image_key: Some(build_image_key(HOUSE)),
        photos: vec!["https://cdn.example/house.jpg?v=2".into(), CUP.into()],
        ..PostProduct::default()
    }
}

fn build_own(key: &str) -> PostPicture {
    PostPicture {
        image_key: key.to_string(),
        image_url: None,
    }
}

fn list_keys(rows: &[PostPicture]) -> Vec<&str> {
    rows.iter().map(|row| row.image_key.as_str()).collect()
}

#[test]
fn list_own_and_shop() {
    let own = build_image_key("own");
    let choice = PictureChoice::build(&build_product(), vec![build_own(&own)]);
    let (house, cup) = (build_image_key(HOUSE), build_image_key(CUP));
    assert_eq!(list_keys(&choice.own), [own.as_str()]);
    assert_eq!(list_keys(&choice.shop), [house.as_str(), cup.as_str()]);
    assert_eq!(choice.shop[1].image_url.as_deref(), Some(CUP));
    assert!(choice.has_picture(&own) && choice.has_picture(&cup));
    assert!(!choice.has_picture(&build_image_key("other")));
    assert_eq!(build_product().find_shop_photo(&cup), Some(CUP));
    assert_eq!(build_product().find_shop_photo(&own), None);
}

#[test]
fn show_picture_of_post() {
    let old = build_image_key("old");
    let product = PostProduct {
        image_key: Some(old.clone()),
        ..PostProduct::default()
    };
    let choice = PictureChoice::build(
        &product,
        vec![build_own(&build_image_key("own")), build_own(&old)],
    );
    assert_eq!(choice.own[0].image_key, old);
    assert_eq!((choice.own.len(), choice.shop.len()), (2, 0));
    let empty = PictureChoice::build(&PostProduct::default(), Vec::new());
    assert_eq!(empty, PictureChoice::default());
}

#[test]
fn reject_picture_after_post() {
    let now = Utc::now();
    let post = Post {
        product: build_product(),
        ..Post::default()
    };
    assert!(post.validate_new_picture(now).is_ok());
    let used = Post {
        used_at: Some(now),
        ..post.clone()
    };
    assert!(used.validate_new_picture(now).is_err());
    let changed = post.clone().build_with_picture("images/new");
    assert_eq!(changed.product.image_key.as_deref(), Some("images/new"));
    assert_eq!(changed.words, post.words);
}
