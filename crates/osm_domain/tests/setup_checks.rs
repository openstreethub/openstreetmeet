//! Checks of the rules and inventory that the organizer enters.

#[expect(dead_code)]
mod common;

use common::{inventory, rules};
use osm_domain::{
    AgeRange, Color, Division, InventoryError, Lift, Mass, Plate, PlateStock, Rules, RulesError,
    Sex, ShortText, WeightClasses, validate_inventory, validate_rules,
};

const ZERO: Mass = Mass::from_grams(0);
const NEGATIVE: Mass = Mass::from_grams(-1);

/// Checks the rules of a dip meet after an edit.
fn edit(edit: impl FnOnce(&mut Rules)) -> Result<(), RulesError> {
    let mut rules = rules([Lift::Dip]);
    edit(&mut rules);
    validate_rules(&rules)
}

fn divisions(names: &[&str]) -> Vec<Division> {
    names
        .iter()
        .map(|name| Division {
            name: ShortText::new(name).unwrap(),
            age: None,
        })
        .collect()
}

#[test]
fn accepts_a_zero_opener_but_no_negative_one() {
    assert_eq!(edit(|rules| rules.lifts.dip.minimum_opener = ZERO), Ok(()));
    assert_eq!(
        edit(|rules| rules.lifts.dip.minimum_opener = NEGATIVE),
        Err(RulesError::NegativeOpener(Lift::Dip))
    );
}

#[test]
fn refuses_jumps_that_do_not_add_weight() {
    for jump in [ZERO, NEGATIVE] {
        assert_eq!(
            edit(|rules| rules.lifts.dip.minimum_jump = jump),
            Err(RulesError::NoJump(Lift::Dip))
        );
        assert_eq!(
            edit(|rules| rules.lifts.dip.record_micro_jumps.push(jump)),
            Err(RulesError::NoRecordJump(Lift::Dip))
        );
    }
}

#[test]
fn ignores_lifts_outside_the_format() {
    assert_eq!(edit(|rules| rules.lifts.squat.minimum_jump = ZERO), Ok(()));
}

#[test]
fn refuses_negative_tolerances() {
    assert_eq!(
        edit(|rules| rules.upper_tolerance = NEGATIVE),
        Err(RulesError::NegativeTolerance)
    );
    assert_eq!(
        edit(|rules| rules.lower_tolerance = Some(NEGATIVE)),
        Err(RulesError::NegativeTolerance)
    );
    assert_eq!(edit(|rules| rules.lower_tolerance = Some(ZERO)), Ok(()));
}

#[test]
fn refuses_a_weight_class_without_weight() {
    for limit in [ZERO, NEGATIVE] {
        let classes = WeightClasses::new([limit, Mass::from_grams(66_000)]);
        assert_eq!(
            edit(|rules| {
                rules.weight_classes.insert(Sex::M, classes);
            }),
            Err(RulesError::EmptyWeightClass(Sex::M))
        );
    }
}

#[test]
fn needs_at_least_one_division() {
    assert_eq!(
        edit(|rules| rules.divisions.clear()),
        Err(RulesError::NoDivision)
    );
}

#[test]
fn refuses_two_divisions_with_the_same_name() {
    assert_eq!(
        edit(|rules| rules.divisions = divisions(&["Élite", "Master", "élite"])),
        Err(RulesError::DuplicateDivision)
    );
}

#[test]
fn refuses_a_maximum_age_not_above_the_minimum() {
    assert!(AgeRange::new(18, Some(19)).is_some());
    assert!(AgeRange::new(35, None).is_some());
    assert_eq!(AgeRange::new(35, Some(35)), None);
    assert_eq!(AgeRange::new(35, Some(18)), None);
}

#[test]
fn checks_the_bar_and_collars() {
    let mut inventory = inventory();
    inventory.bar.collars = ZERO;
    assert_eq!(validate_inventory(&inventory), Ok(()));

    inventory.bar.collars = NEGATIVE;
    assert_eq!(
        validate_inventory(&inventory),
        Err(InventoryError::NegativeCollars)
    );

    inventory.bar.weight = ZERO;
    assert_eq!(
        validate_inventory(&inventory),
        Err(InventoryError::WeightlessBar)
    );
}

#[test]
fn refuses_a_plate_without_weight() {
    for weight in [ZERO, NEGATIVE] {
        let color = Color {
            red: 255,
            green: 0,
            blue: 0,
        };
        let mut inventory = inventory();
        inventory.plates = [Mass::from_grams(20_000), weight]
            .map(|weight| PlateStock {
                plate: Plate { weight, color },
                count: 2,
            })
            .to_vec();
        assert_eq!(
            validate_inventory(&inventory),
            Err(InventoryError::WeightlessPlate)
        );
    }
}
