//! Domain types and rules for running a streetlifting competition.
//!
//! A [`Meet`] and everything in it implement serde's `Serialize` and
//! `Deserialize`. Their JSON goes into the competition file, so every change to it,
//! even a new field, needs a new `schema_version` and a migration for the files
//! people already have. Reading refuses fields it does not know: add
//! `#[serde(deny_unknown_fields)]` to each new type with named fields.

mod event;
mod loading;
mod mass;
mod meet;
mod order;
mod presets;
mod proposal;
mod ranking;
mod record;
mod ris;
mod rules;
mod validate;

pub use osl_domain::ris::Edition as RisEdition;

pub use event::{
    AthleteStatus, Attempt, AttemptId, AttemptTable, Declaration, Event, EventId, EventKind,
    Judgment, Override, OverrideError,
};
pub use loading::{Bar, Color, ImpossibleLoad, Inventory, Plate, PlateStock};
pub use mass::{Mass, MassError};
pub use meet::{
    AgeRange, Division, Entry, EntryError, EntryId, Flight, Meet, MeetStarted, Sex, WeightClass,
    WeightClasses, validate_entry,
};
pub use order::{current_attempt, lifting_order};
pub use presets::{Preset, default_preset, presets};
pub use proposal::proposed_load;
pub use ranking::{class_places, cross_class_places};
pub use ris::ris_score;
pub use rules::{
    Format, Lift, LiftRules, OrderTieBreak, PerLift, RankTieBreak, RankingFormula, Rules,
};
pub use validate::{
    AppealError, LoadCorrectionError, RuleViolation, RulesError, SkipError, validate_appeal,
    validate_declaration, validate_load_correction, validate_rules, validate_skip,
};
