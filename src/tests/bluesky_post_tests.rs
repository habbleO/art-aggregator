use std::assert_matches;

use crate::bluesky_post::{BlueskyPost, Cursor};
use crate::bluesky_post::{BlueskyPost, Cursor};

const SAMPLE_RESPONSE: &str = include_str!("sample_author_feed_response.json");

#[test]
fn test_parse_response() {
    // Todo: Add more granular checks and multiple different sample responses.
    let (posts, cursor) = BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

    // Check the cursor is correct.
    assert!(cursor.is_some());
    assert_eq!(Some(Cursor(String::from("2026-12-04T01:18:04.185Z"))), cursor);

    // Check that each post is parsed.
    assert_eq!(5, posts.len());
    assert_eq!(5, posts.len());

    // The three posts in the response.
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
    assert_eq!(None, first_post_images[0].alt_text());
    assert_eq!(None, first_post_images[1].alt_text());


    // The second post has zero images (but one video).
    let second_post_images = second_post.get_images();
    assert_eq!(0, second_post_images.len());


    // The third post has one image.
    let third_post_images = third_post.get_images();
    assert_eq!(1, third_post_images.len());

    // The third post has no alt text.
    assert_eq!(None, third_post_images[0].alt_text());
    // The third post has no alt text.
    assert_eq!(None, third_post_images[0].alt_text());


    // The fourth post has one image.
    let fourth_post_images = fourth_post.get_images();
    assert_eq!(1, fourth_post_images.len());

    // The fourth post has alt text.
    assert_matches!(fourth_post_images[0].alt_text(), Some(_));
    assert_eq!(fourth_post_images[0].alt_text(), Some("A drawing of Evangeline Morgan in her lower wards outfit holding up a sparkler firework. She has an emotionless and cold expression on her face despite the warm glow of the firework. Neon Lights illuminate the ground at her feet.\n"));


    // The fifth post has one image.
    let fifth_post_images = fifth_post.get_images();
    assert_eq!(1, fifth_post.len());

    // The fifth post has no alt text.
    assert_eq!(None, fourth_post_images[0].alt_text());


    // Check text.

    assert!(first_post.text().is_some());
    assert!(second_post.text().is_some());
    assert!(third_post.text().is_some());
    assert!(fourth_post.text().is_some());
    assert!(fifth_post.text().is_none(), "{:?}", fifth_post.text());
}