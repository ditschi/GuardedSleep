//! Sans-IO sound classification for the dev build (`spike-sound-classification`). No files, no
//! clocks, no threads: the platform passes audio and time in. Nothing here reads or changes an alert.
#![forbid(unsafe_code)]

pub mod collector;
pub mod frontend;
pub mod groups;
pub mod head;
pub mod model;
pub mod resample;
