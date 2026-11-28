//! Reference retrieval and citation identity, independent of the tutor's learner state.

pub mod citations;
pub mod retrieval;

/// One stored passage and its source location. Scores rank matches; they are not confidence.
#[derive(Clone, Debug, PartialEq)]
pub struct Passage {
    pub id: String,
    pub source_file: String,
    pub page_start: i32,
    pub page_end: i32,
    pub text: String,
    pub similarity: f64,
}
