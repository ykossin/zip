//! Extended timestamp extra field support

use crate::types::DateTime;

/// Extended timestamp extra field
#[derive(Debug, Clone)]
pub struct ExtendedTimestamp {
    /// Modification time
    pub mod_time: Option<DateTime>,
    /// Access time
    pub access_time: Option<DateTime>,
    /// Creation time
    pub create_time: Option<DateTime>,
}

impl ExtendedTimestamp {
    /// Create a new ExtendedTimestamp
    pub fn new(mod_time: Option<DateTime>, access_time: Option<DateTime>, create_time: Option<DateTime>) -> Self {
        Self {
            mod_time,
            access_time,
            create_time,
        }
    }
}

