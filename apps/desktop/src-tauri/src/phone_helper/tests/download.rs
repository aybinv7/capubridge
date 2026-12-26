use crate::commands::wireless::encode_qr;
use crate::phone_helper::download::helper_download;

#[test]
fn the_code_carries_the_link_next_to_it() {
    let download = helper_download().expect("a download");
    let encoded = encode_qr(&download.link).expect("a code");
    assert_eq!(download.qr.size, encoded.size);
    assert_eq!(download.qr.path, encoded.path);
}

#[test]
fn the_link_outlives_this_release() {
    let link = helper_download().expect("a download").link;
    assert!(link.starts_with("https://"));
    assert!(link.contains("/releases/latest/download/"));
    assert!(link.ends_with("/capubridge-android.apk"));
}
