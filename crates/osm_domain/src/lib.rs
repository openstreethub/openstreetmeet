//! Domain types and rules for running a Streetlifting competition.
//!
//! The competition file stores a [`Meet`] as JSON. When you change one of its
//! types, add a migration so that existing files still open.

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
mod text;
mod validate;

pub use osl_domain::ris::Edition as RisEdition;

pub use event::{
    AthleteAction, AthleteStatus, Attempt, AttemptAction, AttemptId, AttemptTable, Declaration,
    Event, EventId, EventKind, Judgment, Override, OverrideError,
};
pub use loading::{Bar, Color, ImpossibleLoad, Inventory, Plate, PlateStock};
pub use mass::{Bodyweight, BodyweightError, Mass, MassError, NonZeroMass};
pub use meet::{
    AgeRange, AgeRangeError, Division, Divisions, DivisionsError, Entry, EntryError, EntryId,
    Flight, Meet, MeetDays, MeetDaysError, MeetDetails, MeetStarted, PlatformNumber, Sex,
    WeightClass, WeightClasses, validate_entry,
};
pub use order::{current_attempt, lifting_order};
pub use presets::{Preset, default_preset, presets};
pub use proposal::proposed_load;
pub use ranking::{class_places, cross_class_places};
pub use ris::ris_score;
pub use rules::{
    Format, Lift, LiftRules, OrderTieBreak, PerLift, RankTieBreak, RankingFormula, Rules,
};
pub use text::{ShortText, ShortTextError};
pub use validate::{
    AppealError, LoadCorrectionError, RuleViolation, RulesError, SkipError, validate_appeal,
    validate_declaration, validate_load_correction, validate_rules, validate_skip,
};
