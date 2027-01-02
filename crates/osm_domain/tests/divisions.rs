use osm_domain::{AgeRange, AgeRangeError, Division, Divisions, DivisionsError, ShortText};

fn divisions(names: &[&str]) -> Result<Divisions, DivisionsError> {
    Divisions::new(names.iter().map(|name| Division {
        name: ShortText::new(name).unwrap(),
        age: None,
    }))
}

#[test]
fn keeps_the_order_of_the_organizer() {
    let divisions = divisions(&["Open", "Master", "Junior"]).unwrap();
    let names: Vec<_> = divisions
        .as_slice()
        .iter()
        .map(|division| division.name.as_str())
        .collect();
    assert_eq!(names, ["Open", "Master", "Junior"]);
}

#[test]
fn needs_at_least_one_division() {
    assert_eq!(divisions(&[]), Err(DivisionsError::Empty));
}

#[test]
fn refuses_two_divisions_with_the_same_name() {
    assert_eq!(
        divisions(&["Élite", "Master", "élite"]),
        Err(DivisionsError::DuplicateName)
    );
}

#[test]
fn refuses_a_maximum_age_not_above_the_minimum() {
    assert!(AgeRange::new(18, Some(19)).is_ok());
    assert!(AgeRange::new(35, None).is_ok());
    assert_eq!(AgeRange::new(35, Some(35)), Err(AgeRangeError));
    assert_eq!(AgeRange::new(35, Some(18)), Err(AgeRangeError));
}
