use chrono::{Days, NaiveDate};
use osm_domain::{MeetDays, MeetDaysError};

const FIRST: NaiveDate = NaiveDate::from_ymd_opt(2027, 5, 15).unwrap();

#[test]
fn accepts_a_one_day_meet() {
    let days = MeetDays::new(FIRST, FIRST).unwrap();
    assert_eq!((days.first(), days.last()), (FIRST, FIRST));
}

#[test]
fn refuses_a_last_day_before_the_first() {
    assert_eq!(
        MeetDays::new(FIRST, FIRST - Days::new(1)),
        Err(MeetDaysError::EndsBeforeStart)
    );
}

#[test]
fn refuses_a_meet_longer_than_a_week() {
    assert!(MeetDays::new(FIRST, FIRST + Days::new(6)).is_ok());
    assert_eq!(
        MeetDays::new(FIRST, FIRST + Days::new(7)),
        Err(MeetDaysError::TooLong)
    );
}
