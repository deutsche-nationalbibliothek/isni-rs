//! This library provides functions for working with ISSNs/ORCIDs. The
//! library focuses on a simple API, high performance, and minimal
//! dependencies on other libraries.

mod error;
mod isni;
mod orcid;

pub use error::Error;
pub use isni::Isni;
pub use orcid::Orcid;
