pub mod helpers;
pub mod prelude;

pub mod app;
pub mod interface;
pub mod routes;
pub mod wallet;

pub const PROJECT_NAME: &str = "Naked Eagle";
pub const PROJECT_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
