//! The policy's choices as the rules read them: osc-ident-config's, where
//! a tuning policy resolves to them, and the forms six of them take.

pub use osc_ident_config::policy::*;
pub use osc_ident_config::tuning::{
    CurrentLoop, Observer, PotJump, StallRelease, StallSpeed, Yield,
};
