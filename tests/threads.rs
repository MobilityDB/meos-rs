//! MEOS keeps the time zone, the collation and the PROJ context per thread and sets each up on
//! its first use in a thread, while its error handler is one for the process. A thread other
//! than the one that initialized MEOS uses it as that one does, and the values move to it.

use meos::*;

#[test]
fn a_second_thread_uses_meos_and_the_values_of_the_first() {
    meos_initialize_timezone("Europe/Madrid");
    let tfloat: TFloat = "[1@2001-01-01, 2@2001-01-02]".parse().unwrap();
    let text = tfloat.to_string();
    std::thread::spawn(move || {
        // The error handler is the process's, so the error reaches the caller.
        let error = "garbage"
            .parse::<TFloat>()
            .expect_err("MEOS can't read the text");
        assert_eq!(
            error.to_string(),
            "Missing delimeter character '@': garbage"
        );
        // The thread takes the program's time zone on its first use of one.
        assert_eq!(tfloat.to_string(), text);
        // It sets up its collation on its first comparison of texts.
        let ttext: TText = "[BBB@2001-01-01, AAA@2001-01-02]".parse().unwrap();
        assert_eq!(ttext.min_value(), "AAA");
        // `tfloat`, made on the first thread, is dropped on this one.
    })
    .join()
    .unwrap();
}
