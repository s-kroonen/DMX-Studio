//! Shared helpers for the integration tests.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use venue::{
    Id, Point2, Point3, Rule, Shape, Source, StoredRule, Venue, VenueParts, Zone, import_v1,
};

/// The v1 venue file in the repository.
pub fn v1_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/research/previous-version/venue-config-2026-11-26.json")
}

/// A fresh, empty folder under the system temp folder; `venue` inside it is the venue folder.
pub fn scratch(name: &str) -> PathBuf {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("venue-test-{}-{name}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The v1 venue plus a zone of each rule and a profile with a library source: every kind of data.
pub fn full_parts() -> VenueParts {
    let (venue, _) = import_v1(&v1_file()).unwrap();
    let mut parts = venue.parts().clone();
    let zone = |id: &str, rule| Zone {
        id: Id::new(id).unwrap(),
        name: id.to_owned(),
        shape: Shape::Box {
            min: Point3 {
                x: 1.0,
                y: 1.0,
                z: 0.0,
            },
            max: Point3 {
                x: 1.3,
                y: 1.75,
                z: 2.0,
            },
        },
        rule: StoredRule::Known(rule),
    };
    parts.zones = Some(vec![
        zone("dark", Rule::Dark),
        zone("door", Rule::KeepOut),
        zone("both", Rule::Both),
        Zone {
            id: Id::new("corner").unwrap(),
            name: "corner".to_owned(),
            shape: Shape::Prism {
                floor: vec![
                    Point2 { x: -1.2, y: 1.0 },
                    Point2 { x: -0.8, y: 1.0 },
                    Point2 { x: -0.8, y: 1.6 },
                ],
                z_min: 0.0,
                z_max: 1.5,
            },
            rule: StoredRule::Known(Rule::KeepOut),
        },
    ]);
    parts.profiles[0].source = Some(Source {
        library_id: Id::new("lib-1").unwrap(),
        revision: 3,
    });
    parts
}

/// The full venue, built.
pub fn full_venue() -> Venue {
    Venue::build(full_parts())
}

/// Ids as text, for short asserts.
pub fn id(text: &str) -> Id {
    Id::new(text).unwrap()
}
