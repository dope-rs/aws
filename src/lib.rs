pub mod creds;
pub mod error;
pub mod http;
pub mod ops;
pub mod protocol;
pub mod region;
pub mod sigv4;
pub mod transport;

mod runtime;
mod xml;

pub use error::Error;

pub type Result<T> = core::result::Result<T, Error>;
