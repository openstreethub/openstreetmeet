use chrono::{Days, NaiveDate};
use osm_domain::{MeetDetails, MeetDetailsError};

const fn first_day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 5, 15).unwrap()
}

#[test]
fn needs_only_a_name_and_days() {
    let details = MeetDetails::new("Open de Lyon", first_day(), first_day()).unwrap();

    assert_eq!(details.name(), "Open de Lyon");
    assert_eq!(details.first_day(), first_day());
    assert_eq!(details.last_day(), first_day());
    assert_eq!(details.city, None);
    assert_eq!(details.country, None);
    assert_eq!(details.federation, None);
}

#[test]
fn refuses_a_blank_name() {
    assert_eq!(
        MeetDetails::new("  ", first_day(), first_day()),
        Err(MeetDetailsError::MissingName)
    );
}

#[test]
fn refuses_a_last_day_before_the_first() {
    assert_eq!(
        MeetDetails::new("Open de Lyon", first_day(), first_day() - Days::new(1)),
        Err(MeetDetailsError::EndsBeforeStart)
    );
}
