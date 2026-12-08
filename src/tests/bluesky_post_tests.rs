use crate::bluesky_post::{BlueskyPost, Cursor};

const SAMPLE_RESPONSE: &str = include_str!("sample_author_feed_response.json");

#[test]
fn test_response_images() {
    let (posts, _) =
        BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

    // The five posts in the response.
    let first_post = &posts[0];
    let second_post = &posts[1];
    let third_post = &posts[2];
    let fourth_post = &posts[3];
    let fifth_post = &posts[4];

    // Check images.

    // The first post has two images.
    let first_post_images = first_post.get_images();
    assert_eq!(2, first_post_images.len());

    // The first post has no alt text.
    assert!(first_post_images[0].alt_text().is_none());
    assert!(first_post_images[1].alt_text().is_none());

    // The first post's image fullsize fields should not be empty.
    // Todo: Add a regex to check that the fullsize fields are a valid url.
    assert!(!first_post_images[0].fullsize().is_empty());
    assert!(!first_post_images[1].fullsize().is_empty());

    // The second post has zero images (but one video).
    let second_post_images = second_post.get_images();
    assert_eq!(0, second_post_images.len());

    // The third post has one image.
    let third_post_images = third_post.get_images();
    assert_eq!(1, third_post_images.len());

    // The third post has no alt text.
    assert!(third_post_images[0].alt_text().is_none());

    // The third post's image fullsize field should not be empty.
    assert!(!third_post_images[0].fullsize().is_empty());

    // The fourth post has one image.
    let fourth_post_images = fourth_post.get_images();
    assert_eq!(1, fourth_post_images.len());

    // The fourth post has alt text.
    assert!(fourth_post_images[0].alt_text().is_some());

    // The fourth post's image fullsize field should not be empty.
    assert!(!fourth_post_images[0].fullsize().is_empty());

    // The fifth post has one image.
    let fifth_post_images = fifth_post.get_images();
    assert_eq!(1, fifth_post_images.len());

    // The fifth post has no alt text.
    assert!(fifth_post_images[0].alt_text().is_none());

    // The fifth post's image fullsize field should not be empty.
    assert!(!fifth_post_images[0].fullsize().is_empty());
}

#[test]
fn test_response_cursor() {
    let (_, cursor) =
        BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

    // Check the cursor is correct.
    assert!(cursor.is_some());
    assert_eq!(
        Some(Cursor(String::from("2026-12-04T01:18:04.185Z"))),
        cursor
    );
}

#[test]
fn test_response_post_length() {
    let (posts, _) =
        BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

    // Check that each post is parsed.
    assert_eq!(5, posts.len());
}

#[test]
fn test_response_text() {
    let (posts, _) =
        BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

    // Check text. Todo: check that the text is also correct and matches the post.

    assert!(posts[0].text().is_some());
    assert!(posts[1].text().is_some());
    assert!(posts[2].text().is_some());
    assert!(posts[3].text().is_some());
    assert!(posts[4].text().is_none());
}
