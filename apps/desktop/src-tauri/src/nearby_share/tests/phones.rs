use hyper::StatusCode;

use super::bench::Bench;

#[tokio::test]
async fn a_phone_is_only_sent_to_after_an_accepted_share_and_its_own_yes() {
    let mut bench = Bench::start().await;
    let phone = bench.phone();
    assert_eq!(phone.introduce(Some(4000)).await, StatusCode::FORBIDDEN);
    assert!(bench.phones().is_empty());

    let message = phone.message("hello");
    let (answer, ()) = tokio::join!(phone.prepare(&message), async {
        let (id, _) = bench.offered().await;
        assert!(bench.receiver.answer(&id, true));
    });
    assert_eq!(answer.0, StatusCode::NO_CONTENT);
    assert_eq!(bench.phones().len(), 1);
    assert_eq!(bench.phones()[0].port, None);

    assert_eq!(phone.introduce(Some(4000)).await, StatusCode::OK);
    assert_eq!(bench.phones()[0].port, Some(4000));
    assert_eq!(bench.phones()[0].name, "Test phone");
    assert_eq!(phone.introduce(None).await, StatusCode::OK);
    assert_eq!(bench.phones()[0].port, None);
}

#[tokio::test]
async fn nobody_can_speak_for_another_phone() {
    let bench = Bench::start().await;
    let anonymous =
        super::phone::Phone::anonymous(bench.receiver.port(), bench.identity.fingerprint());
    assert_eq!(anonymous.introduce(Some(4000)).await, StatusCode::FORBIDDEN);
}
