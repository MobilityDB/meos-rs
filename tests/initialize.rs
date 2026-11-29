//! The crate initializes MEOS before its first call into it. In a test binary of its own, so
//! no other test calls `meos_initialize` first.

use meos::TFloat;

/// Without its error handler, MEOS ends the process on its first error.
#[test]
fn a_meos_error_before_any_initialization_reaches_the_caller() {
    let error = "garbage"
        .parse::<TFloat>()
        .expect_err("MEOS can't read the text");
    assert_eq!(
        error.to_string(),
        "Missing delimeter character '@': garbage"
    );
}
