use image::RgbaImage;

use crate::nearby_send::clipboard::keep_picture;

#[test]
fn every_copied_picture_is_kept_apart_from_the_one_before() {
    let folder = tempfile::tempdir().expect("folder");
    let picture = |shade| RgbaImage::from_pixel(3, 2, image::Rgba([shade, 0, 0, 255]));
    let first = keep_picture(folder.path(), &picture(1)).expect("saved");
    let second = keep_picture(folder.path(), &picture(2)).expect("saved");
    assert_ne!(first, second);
    assert_eq!(first.file_name(), second.file_name());
    let read = image::open(first).expect("a picture").into_rgba8();
    assert_eq!(read, picture(1));
}
