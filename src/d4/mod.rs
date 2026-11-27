//! Learner-controlled memory and command-triggered discussion compaction.

pub(crate) mod command;
pub(crate) mod compaction;
pub(crate) mod memory;
pub(crate) mod proposal;

#[cfg(test)]
pub(crate) mod tests;
