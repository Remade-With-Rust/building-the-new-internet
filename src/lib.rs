//! `newinternet`: the front door for building on the MATA network.
//!
//! The binary is a thin shell over this library: the playbook's gates
//! ([`gates`]), the crate catalogue and `swap` ([`swap`]), the tutorials
//! ([`learn`]), starter apps ([`scaffold`]) and the generator that keeps the
//! Agent Skill in sync with `content/` ([`generate`]).

pub mod content;
pub mod embedded;
pub mod gates;
pub mod generate;
pub mod learn;
pub mod project;
pub mod report;
pub mod rustscan;
pub mod scaffold;
pub mod swap;
