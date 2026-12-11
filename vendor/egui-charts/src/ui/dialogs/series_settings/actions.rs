// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Actions from the series settings dialog.

use crate::chart::series::{SeriesId, SeriesSettings};

/// Actions from the series settings dialog
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SeriesSettingsAction {
    /// No action
    None,
    /// Cancel changes
    Cancel,
    /// Apply settings to series
    Apply(SeriesId, Box<SeriesSettings>),
}
