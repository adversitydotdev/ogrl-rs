//! Core OGRL (Open Governance Reference Language) implementation covering RFC 0001 and RFC 0002.

pub mod baselines;
pub mod bundle;
pub mod canonical;
pub mod comments;
pub mod constraints;
pub mod graph;
pub mod ids;
pub mod merge;
pub mod model;
pub mod parameters;
pub mod resources;
pub mod rules;
pub mod snapshot;
pub mod sprs;
pub mod status;
pub mod time;
pub mod yaml;

pub use bundle::{BundleManifest, LoadedBundle, LoadedObject};
pub use constraints::{Diagnostic, Severity, StorageOrigin, Violation};
pub use graph::Graph;
pub use merge::{MergeError, MergeInputStats, MergeReport, merge_bundles, write_merge_output};
pub use model::{
    ObjectType, OgrlObject, SPEC_VERSION, readable_spec_version, readable_spec_version_label,
    spec_is_0_2,
};
pub use resources::check_policy_procedure_resources;
pub use rules::{
    RuleLoadError, RuleOutcome, RuleOutcomeKind, RuleSubject, SNAPSHOT_MEDIA_TYPE,
    SnapshotDocument, evaluate_rule, parse_snapshot,
};
pub use snapshot::{SnapshotOptions, build_snapshot_tar_gz, collect_snapshot_diagnostics};
