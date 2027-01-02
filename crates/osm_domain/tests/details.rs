use chrono::{Days, NaiveDate};
use osm_domain::{MeetDetails, MeetDetailsError, ShortText, ShortTextError};

fn details(first_day: NaiveDate, last_day: NaiveDate) -> Result<MeetDetails, MeetDetailsError> {
    MeetDetails::new(ShortText::new("Open de Lyon").unwrap(), first_day, last_day)
}

const fn day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 5, 15).unwrap()
}

#[test]
fn needs_only_a_name_and_days() {
    let details = details(day(), day()).unwrap();

    assert_eq!(details.name.as_str(), "Open de Lyon");
    assert_eq!(details.first_day(), day());
    assert_eq!(details.last_day(), day());
    assert_eq!(details.city, None);
    assert_eq!(details.country, None);
    assert_eq!(details.federation, None);
}

#[test]
fn refuses_a_last_day_before_the_first() {
    assert_eq!(
        details(day(), day() - Days::new(1)),
        Err(MeetDetailsError::EndsBeforeStart)
    );
}

#[test]
fn refuses_a_meet_longer_than_two_weeks() {
    assert!(details(day(), day() + Days::new(13)).is_ok());
    assert_eq!(
        details(day(), day() + Days::new(14)),
        Err(MeetDetailsError::TooLong)
    );
}

#[test]
fn cleans_up_spaces_and_line_breaks() {
    let text = ShortText::new("  Open\n de\t Lyon ").unwrap();
    assert_eq!(text.as_str(), "Open de Lyon");
}

#[test]
fn refuses_a_blank_text() {
    for blank in ["", "  ", "\n"] {
        assert_eq!(ShortText::new(blank), Err(ShortTextError::Blank));
    }
}

#[test]
fn refuses_a_text_over_100_characters() {
    assert!(ShortText::new(&"é".repeat(100)).is_ok());
    assert_eq!(
        ShortText::new(&"é".repeat(101)),
        Err(ShortTextError::TooLong)
    );
}
