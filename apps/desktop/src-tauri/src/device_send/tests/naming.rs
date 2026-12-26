use crate::device_send::phone_names::{Entry, FreeNames};

fn free(existing: &[&str]) -> FreeNames {
    FreeNames::new(existing.iter().map(ToString::to_string))
}

#[test]
fn never_takes_a_name_that_is_in_use_whatever_its_case() {
    let mut names = free(&["Trip.JPG", "trip (2).jpg"]);
    assert_eq!(names.claim("", "trip.jpg", Entry::File), "trip (3).jpg");
    assert_eq!(names.claim("", "trip.jpg", Entry::File), "trip (4).jpg");
}

#[test]
fn numbers_a_folder_after_its_whole_name() {
    let mut names = free(&["v1.2", ".env"]);
    assert_eq!(names.claim("", "v1.2", Entry::Folder), "v1.2 (2)");
    assert_eq!(names.claim("", ".env", Entry::File), ".env (2)");
}

#[test]
fn a_name_is_only_taken_in_its_own_folder() {
    let mut names = free(&["a.txt"]);
    assert_eq!(names.claim("notes", "a.txt", Entry::File), "notes/a.txt");
    assert_eq!(
        names.claim("notes", "A.txt", Entry::File),
        "notes/A (2).txt"
    );
}

#[test]
fn replaces_what_android_refuses_and_cannot_leave_the_folder() {
    let mut names = free(&[]);
    assert_eq!(names.claim("", "a:b?.txt", Entry::File), "a_b_.txt");
    assert_eq!(names.claim("", "../x", Entry::File), ".._x");
    assert_eq!(names.claim("", "..", Entry::Folder), "file");
}

#[test]
fn shortens_long_names_by_bytes_and_keeps_the_extension() {
    let mut names = free(&[]);
    let long = format!("{}.jpg", "صورة".repeat(60));
    let first = names.claim("", &long, Entry::File);
    let second = names.claim("", &long, Entry::File);
    assert!(
        first.ends_with(".jpg") && first.len() <= 240,
        "{}",
        first.len()
    );
    assert!(second.ends_with(" (2).jpg") && second.len() <= 255);
}
