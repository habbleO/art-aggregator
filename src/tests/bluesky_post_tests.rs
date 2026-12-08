use crate::bluesky_post::{BlueskyPost, Cursor, Author, Embed, ImageData};

const SAMPLE_RESPONSE: &str = include_str!("sample_author_feed_response.json");

#[test]
fn test_parse_response() {
    // Todo: Add more granular checks and multiple different sample responses.
    let (posts, cursor) = BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

    // Check the cursor is correct.
    assert!(cursor.is_some());
    assert_eq!(Some(Cursor(String::from("2026-12-04T01:18:09.606Z"))), cursor);

    // Check that each post is parsed.
    assert_eq!(3, posts.len());

    // The first post has two images.
    let first_post_images = posts[0].get_images();
    assert_eq!(2, first_post_images.len());

    // The second post has zero images (but one video).
    let second_post_images = posts[1].get_images();
    assert_eq!(0, second_post_images.len());

    // The third post has one image.
    let third_post_images = posts[2].get_images();
    assert_eq!(1, third_post_images.len());
}