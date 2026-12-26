use hyper::StatusCode;
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};

use super::bench::Bench;
use crate::nearby_share::desk::{ClipboardContent, CopiedAs, ShareEvent};

fn picture(format: ImageFormat) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 20, Rgb([200, 40, 40])))
        .write_to(&mut bytes, format)
        .expect("picture");
    bytes.into_inner()
}

/// The same picture, marked the way a phone held upright does: turn it a quarter clockwise.
fn sideways_photo() -> Vec<u8> {
    let jpeg = picture(ImageFormat::Jpeg);
    let exif = [
        0xFF, 0xE1, 0x00, 0x22, b'E', b'x', b'i', b'f', 0, 0, b'M', b'M', 0, 0x2A, 0, 0, 0, 8, 0,
        1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0,
    ];
    [&jpeg[..2], &exif[..], &jpeg[2..]].concat()
}

#[tokio::test]
async fn a_new_phone_is_asked_about_and_its_picture_reaches_the_clipboard() {
    let mut bench = Bench::start().await;
    let phone = bench.phone();
    let photo = sideways_photo();
    let offer = phone.offer(&[("IMG_1.jpg", "image/jpeg", &photo)]);
    let sending = tokio::spawn(async move {
        let (status, accepted) = phone.prepare(&offer).await;
        let accepted = accepted.expect("accepted");
        (status, phone.upload(&accepted, "f0", &photo).await, photo)
    });

    let (id, needs_answer) = bench.offered().await;
    assert!(needs_answer);
    assert!(bench.receiver.waiting_fingerprint(&id).is_some());
    assert!(bench.receiver.answer(&id, true));

    let (prepared, uploaded, photo) = sending.await.expect("sending");
    assert_eq!((prepared, uploaded), (StatusCode::OK, StatusCode::OK));
    let ShareEvent::Arrived { files, copied, .. } = bench.event().await else {
        panic!("expected an arrival");
    };
    assert_eq!(copied, Some(CopiedAs::Picture));
    assert!(files[0]
        .thumbnail
        .as_deref()
        .is_some_and(|t| t.starts_with("data:image/jpeg")));
    assert_eq!(std::fs::read(&files[0].path).expect("saved"), photo);
    match bench.copied().as_slice() {
        [ClipboardContent::Picture(picture)] => {
            assert_eq!((picture.width(), picture.height()), (20, 40));
        }
        _ => panic!("expected one picture on the clipboard"),
    }
}

#[tokio::test]
async fn a_trusted_phone_is_not_asked_about() {
    let mut bench = Bench::start().await;
    let phone = bench.trusted_phone();
    let (_, accepted) = phone
        .prepare(&phone.offer(&[("notes.pdf", "application/pdf", b"pdf")]))
        .await;
    let (_, needs_answer) = bench.offered().await;
    assert!(!needs_answer);
    phone
        .upload(&accepted.expect("accepted"), "f0", b"pdf")
        .await;
    let ShareEvent::Arrived { copied, .. } = bench.event().await else {
        panic!("expected an arrival");
    };
    assert_eq!(copied, None);
    assert!(bench.copied().is_empty());
    assert_eq!(bench.file_names(), ["notes.pdf"]);
}

#[tokio::test]
async fn several_pictures_are_saved_but_leave_the_clipboard_alone() {
    let mut bench = Bench::start().await;
    let phone = bench.trusted_phone();
    let photo = picture(ImageFormat::Png);
    let offer = phone.offer(&[
        ("a.png", "image/png", &photo),
        ("b.png", "image/png", &photo),
    ]);
    let accepted = phone.prepare(&offer).await.1.expect("accepted");
    let (first, second) = tokio::join!(
        phone.upload(&accepted, "f0", &photo),
        phone.upload(&accepted, "f1", &photo)
    );
    assert_eq!((first, second), (StatusCode::OK, StatusCode::OK));
    bench.offered().await;
    let ShareEvent::Arrived { files, copied, .. } = bench.event().await else {
        panic!("expected an arrival");
    };
    assert_eq!((files.len(), copied), (2, None));
    assert!(bench.copied().is_empty());
}

#[tokio::test]
async fn a_picture_this_computer_cannot_read_is_copied_as_a_file() {
    let mut bench = Bench::start().await;
    let phone = bench.trusted_phone();
    let accepted = phone
        .prepare(&phone.offer(&[("photo.heic", "image/heic", b"heic")]))
        .await
        .1
        .expect("accepted");
    phone.upload(&accepted, "f0", b"heic").await;
    bench.offered().await;
    let ShareEvent::Arrived { copied, .. } = bench.event().await else {
        panic!("expected an arrival");
    };
    assert_eq!(copied, Some(CopiedAs::File));
    assert!(matches!(
        bench.copied().as_slice(),
        [ClipboardContent::File(_)]
    ));
}

#[tokio::test]
async fn text_goes_straight_to_the_clipboard_and_saves_nothing() {
    let mut bench = Bench::start().await;
    let phone = bench.trusted_phone();
    let (status, _) = phone.prepare(&phone.message("https://example.com/é")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    bench.offered().await;
    let ShareEvent::Arrived { text, copied, .. } = bench.event().await else {
        panic!("expected an arrival");
    };
    assert_eq!(text.as_deref(), Some("https://example.com/é"));
    assert_eq!(copied, Some(CopiedAs::Text));
    assert!(bench.file_names().is_empty());
}

#[tokio::test]
async fn a_file_never_replaces_one_with_the_same_name() {
    let mut bench = Bench::start().await;
    std::fs::write(bench.folder.path().join("notes.txt"), "mine").expect("existing");
    let phone = bench.trusted_phone();
    let accepted = phone
        .prepare(&phone.offer(&[("notes.txt", "application/octet-stream", b"theirs")]))
        .await
        .1
        .expect("accepted");
    phone.upload(&accepted, "f0", b"theirs").await;
    bench.offered().await;
    bench.event().await;
    assert_eq!(bench.file_names(), ["notes (2).txt", "notes.txt"]);
    let kept = std::fs::read_to_string(bench.folder.path().join("notes.txt")).expect("kept");
    assert_eq!(kept, "mine");
}
