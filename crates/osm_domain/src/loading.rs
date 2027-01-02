use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{Lift, Mass, NonZeroMass};

/// A weight plate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plate {
    pub weight: NonZeroMass,
    pub color: Color,
}

/// How many of a plate the meet has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlateStock {
    pub plate: Plate,
    pub count: usize,
}

/// The squat bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bar {
    /// The weight of the bar without collars.
    pub weight: NonZeroMass,
    /// The weight of both collars.
    pub collars: Mass,
}

/// The bar and plates available at the meet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    pub bar: Bar,
    pub plates: Vec<PlateStock>,
}

/// An RGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

/// An error returned when an [`Inventory`] cannot construct a load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the inventory cannot construct this load")]
pub struct ImpossibleLoad {
    /// The closest lower load the inventory can construct, if any.
    pub closest: Option<Mass>,
}

impl Inventory {
    /// Returns the plates to load for a lift, sorted from heaviest to lightest.
    ///
    /// For the squat, returns the plates for one side of the bar, from
    /// inside out.
    ///
    /// # Errors
    ///
    /// Returns [`ImpossibleLoad`] if the inventory cannot construct exactly `load`.
    pub fn plates_for(&self, lift: Lift, load: Mass) -> Result<Vec<Plate>, ImpossibleLoad> {
        match lift {
            Lift::MuscleUp | Lift::Pull | Lift::Dip => find_plates(load, &self.plates),
            Lift::Squat => self.plates_per_side(load),
        }
    }

    fn plates_per_side(&self, load: Mass) -> Result<Vec<Plate>, ImpossibleLoad> {
        let empty_bar = self.bar.weight.get() + self.bar.collars;
        let plates = load
            .checked_sub(empty_bar)
            .ok_or(ImpossibleLoad { closest: None })?;
        let side = Mass::from_grams(plates.grams() / 2);
        let side_stock: Vec<_> = self
            .plates
            .iter()
            .map(|stock| PlateStock {
                count: stock.count / 2,
                ..*stock
            })
            .collect();

        let total = |side| empty_bar + side + side;
        match find_plates(side, &side_stock) {
            Ok(plates) if total(side) == load => Ok(plates),
            Ok(_) => Err(ImpossibleLoad {
                closest: Some(total(side)),
            }),
            Err(ImpossibleLoad { closest }) => Err(ImpossibleLoad {
                closest: closest.map(total),
            }),
        }
    }
}

fn find_plates(load: Mass, stock: &[PlateStock]) -> Result<Vec<Plate>, ImpossibleLoad> {
    let mut lightest_first: Vec<_> = stock.iter().collect();
    lightest_first.sort_by_key(|stock| stock.plate.weight);

    let mut loads = BTreeSet::from([Mass::from_grams(0)]);
    let mut steps = Vec::new();
    for stock in lightest_first {
        let counts = max_count_by_load(stock, &loads, load);
        loads = counts.keys().copied().collect();
        steps.push((stock.plate, counts));
    }

    let closest = loads.last().copied();
    if closest != Some(load) {
        return Err(ImpossibleLoad { closest });
    }

    let mut remaining = load;
    let mut loaded = Vec::new();
    for (plate, counts) in steps.into_iter().rev() {
        for _ in 0..counts[&remaining] {
            loaded.push(plate);
            remaining = remaining
                .checked_sub(plate.weight.get())
                .expect("the loaded plates never exceed the load");
        }
    }
    Ok(loaded)
}

/// Returns every load up to `maximum` that `stock` can make on top of `loads`,
/// with the most plates of `stock` it can use.
fn max_count_by_load(
    stock: &PlateStock,
    loads: &BTreeSet<Mass>,
    maximum: Mass,
) -> BTreeMap<Mass, usize> {
    let mut counts = BTreeMap::new();
    for &load in loads {
        let heavier = iter::successors(Some(load), |&load| Some(load + stock.plate.weight.get()));
        for (load, count) in heavier
            .take_while(|&load| load <= maximum)
            .zip(0..=stock.count)
        {
            let most = counts.entry(load).or_insert(count);
            *most = count.max(*most);
        }
    }
    counts
}
