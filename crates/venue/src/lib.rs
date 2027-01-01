//! The venue model: profiles, fixtures, patch, groups, room and zones; the venue folder on
//! disk; import of the venue file of the previous version (DMX-12).

mod address;
mod fixture;
mod folder;
mod group;
mod id;
mod import_v1;
mod problem;
mod profile;
mod room;
mod venue;
mod zone;

pub use address::{Address, AddressError};
pub use fixture::{
    DEFAULT_WAIT_MS, Fixture, FixtureLimit, MAX_DEFAULT_WAIT_MS, Orientation, Point3, RawAddress,
};
pub use folder::{FORMAT_VERSION, MAX_FILE_BYTES, MAX_FILES, Refused, SaveError, load, save};
pub use group::Group;
pub use id::{Id, IdError};
pub use import_v1::{ImportReport, import_v1};
pub use problem::{Item, Level, Problem};
pub use profile::{
    AngleRange, Axis, AxisDirection, Beam, BeamShape, Calibration, Channel, DarkValue, Function,
    Kind, Limit, MAX_DIMMER_RESPONSE_MS, Motion, NamedRange, Part, PartKind, Profile, ProgramKind,
    ProgramRange, Source,
};
pub use room::{MAX_OUTLINE_POINTS, Point2, Room, Size};
pub use venue::{BlackoutStage, DRIVEN_UNIVERSE, SafetySettings, Venue, VenueParts};
pub use zone::{Rule, Shape, StoredRule, Zone};

#[doc(hidden)]
pub use folder::save::{Stop, save_until};
