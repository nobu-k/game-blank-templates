//! Step 5: show the time
//!
//! The timer starts with your first move. Right now it shows plain seconds,
//! such as 75. Show minutes and seconds instead, with a colon in between and
//! always two digits for the seconds:
//!
//! ```text
//! seconds    0      9     75     600
//! shown    0:00   0:09   1:15  10:00
//! ```
//!
//! Return that text. It's the same trick as in step 1: think of the seconds as
//! a Vec, with 60 of them in each row.

pub fn format_time(seconds: u32) -> String {
    // TODO: replace this line.
    seconds.to_string()
}
