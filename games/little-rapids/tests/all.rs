//! Every integration test of this crate, built as one test binary:
//! each linked binary carries SDL and Prism, so one link beats several.
//! Add a new test file here as a module.

mod rules;
mod sounds;
mod touch;
mod walkthrough;
