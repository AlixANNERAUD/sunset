//! Log macros of this crate.
//!
//! `trace!` and `debug!` produce no code without the `debug-logs` feature.
//! The other levels always come from the `log` crate.

#[allow(unused_imports)]
pub(crate) use log::{error, info, log, warn};

#[cfg(feature = "debug-logs")]
#[allow(unused_imports)]
pub(crate) use log::{debug, trace};

// The arguments are still type checked, so that a build without the feature
// finds the same errors and has no warnings about unused variables.
#[cfg(not(feature = "debug-logs"))]
macro_rules! disabled {
    ($($arg:tt)*) => {
        if false {
            log::trace!($($arg)*)
        }
    };
}

#[cfg(not(feature = "debug-logs"))]
#[allow(unused_imports)]
pub(crate) use {disabled as debug, disabled as trace};
