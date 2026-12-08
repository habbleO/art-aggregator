use crate::cid_list::CidList;
use serial_test::serial;
use std::path::Path;

const TEST_FILE: &str = "src/tests/test_cids.json";

// Potential Todo: Make each test have its own file, so running them serially is not needed.

#[test]
#[serial]
fn test_empty_creation_with_no_file() {
    // Remove file to ensure it does not exist.
    let _ = std::fs::remove_file(TEST_FILE);

    let cid_list = CidList::build(Path::new(TEST_FILE)).expect("Could not build blank list.");

    assert_eq!(0, cid_list.data().len());
}

#[test]
#[serial]
fn test_empty_creation_with_empty_file() {
    // Remove file to ensure it is blank.
    let _ = std::fs::remove_file(TEST_FILE);
    // Create new, empty file.
    let _ = std::fs::write(TEST_FILE, "");

    let cid_list = CidList::build(Path::new(TEST_FILE)).expect("Could not build blank list.");

    assert_eq!(0, cid_list.data().len());
}

#[test]
#[serial]
fn test_empty_start_with_add() {
    // Remove file to ensure it does not exist.
    let _ = std::fs::remove_file(TEST_FILE);

    let mut cid_list = CidList::build(Path::new(TEST_FILE)).expect("Could not build blank list.");

    cid_list
        .add(String::from("abc"))
        .expect("Could not add element.");

    assert!(cid_list.contains("abc"));
    assert_eq!(1, cid_list.data().len());

    let file_str = std::fs::read_to_string(TEST_FILE).expect("Could not read.");

    assert!(file_str.contains("abc"), "{file_str}");
}

#[test]
#[serial]
fn test_duplicate_add() {
    // Remove file to ensure it does not exist.
    let _ = std::fs::remove_file(TEST_FILE);

    let mut cid_list = CidList::build(Path::new(TEST_FILE)).expect("Could not build blank list.");

    cid_list
        .add(String::from("abc"))
        .expect("Could not add element.");

    assert!(cid_list.contains("abc"));
    assert_eq!(1, cid_list.data().len());

    let file_str = std::fs::read_to_string(TEST_FILE).expect("Could not read.");

    assert!(file_str.contains("abc"), "{file_str}");

    cid_list
        .add(String::from("abc"))
        .expect("Could not add element.");

    assert!(cid_list.contains("abc"));
    assert_eq!(1, cid_list.data().len());

    let file_str = std::fs::read_to_string(TEST_FILE).expect("Could not read.");

    assert!(file_str.contains("abc"), "{file_str}");
}

#[test]
#[serial]
fn test_add_multiple() {
    // Remove file to ensure it does not exist.
    let _ = std::fs::remove_file(TEST_FILE);

    let mut cid_list = CidList::build(Path::new(TEST_FILE)).expect("Could not build blank list.");

    cid_list
        .add(String::from("abc"))
        .expect("Could not add element.");

    assert!(cid_list.contains("abc"));
    assert_eq!(1, cid_list.data().len());

    let file_str = std::fs::read_to_string(TEST_FILE).expect("Could not read.");

    assert!(file_str.contains("abc"), "{file_str}");

    cid_list
        .add(String::from("de"))
        .expect("Could not add element.");

    assert!(cid_list.contains("abc"));
    assert!(cid_list.contains("de"));
    assert_eq!(2, cid_list.data().len());

    let file_str = std::fs::read_to_string(TEST_FILE).expect("Could not read.");

    assert!(file_str.contains("abc"), "{file_str}");
    assert!(file_str.contains("de"), "{file_str}");
}
