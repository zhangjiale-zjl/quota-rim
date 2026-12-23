//! QuotaRim domain and persistence. The desktop owns scheduling and presentation.
pub mod config;
pub mod constants;
mod files;
pub mod locale;
pub mod model;
pub mod providers;
pub mod scheduler;
pub mod theme;
pub mod vault;

pub type Result<T> = std::result::Result<T, &'static str>;
