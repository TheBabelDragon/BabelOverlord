use semver::Version;
use serde::{Deserialize, Serialize};
use schemars::JsonSchema;

use crate::error::{SpecError, SpecResult};

/// Official BabelPlugin specification version for this release.
pub const SPEC_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SpecVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl SpecVersion {
    pub fn current() -> Self {
        Self {
            major: 0,
            minor: 1,
            patch: 0,
        }
    }

    pub fn parse(s: &str) -> SpecResult<Self> {
        let v = Version::parse(s).map_err(|e| SpecError::InvalidVersion(e.to_string()))?;
        Ok(Self {
            major: v.major,
            minor: v.minor,
            patch: v.patch,
        })
    }

    pub fn is_compatible_with(&self, other: &Self) -> bool {
        self.major == other.major && other.minor <= self.minor
    }
}

impl std::fmt::Display for SpecVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl From<Version> for SpecVersion {
    fn from(v: Version) -> Self {
        Self {
            major: v.major,
            minor: v.minor,
            patch: v.patch,
        }
    }
}
