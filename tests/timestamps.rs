use dope_aws::sigv4::timestamps;

#[test]
fn unix_epoch() {
    assert_eq!(
        timestamps(0),
        ("19700101T000000Z".into(), "19700101".into())
    );
}

#[test]
fn sigv4_test_suite_instant() {
    assert_eq!(
        timestamps(1_440_938_160),
        ("20150830T123600Z".into(), "20150830".into())
    );
}

#[test]
fn leap_day() {
    let (amz, date) = timestamps(1_583_020_799);
    assert_eq!(amz, "20200229T235959Z");
    assert_eq!(date, "20200229");
}
