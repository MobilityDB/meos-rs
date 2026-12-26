/*****************************************************************************
 *
 * This MobilityDB code is provided under The PostgreSQL License.
 * Copyright (c) 2020-2026, Université libre de Bruxelles and MobilityDB
 * contributors
 *
 * Permission to use, copy, modify, and distribute this software and its
 * documentation for any purpose, without fee, and without a written
 * agreement is hereby granted, provided that the above copyright notice and
 * this paragraph and the following two paragraphs appear in all copies.
 *
 * IN NO EVENT SHALL UNIVERSITE LIBRE DE BRUXELLES BE LIABLE TO ANY PARTY FOR
 * DIRECT, INDIRECT, SPECIAL, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, INCLUDING
 * LOST PROFITS, ARISING OUT OF THE USE OF THIS SOFTWARE AND ITS DOCUMENTATION,
 * EVEN IF UNIVERSITE LIBRE DE BRUXELLES HAS BEEN ADVISED OF THE POSSIBILITY
 * OF SUCH DAMAGE.
 *
 * UNIVERSITE LIBRE DE BRUXELLES SPECIFICALLY DISCLAIMS ANY WARRANTIES,
 * INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY
 * AND FITNESS FOR A PARTICULAR PURPOSE. THE SOFTWARE PROVIDED HEREUNDER IS ON
 * AN "AS IS" BASIS, AND UNIVERSITE LIBRE DE BRUXELLES HAS NO OBLIGATIONS TO
 * PROVIDE MAINTENANCE, SUPPORT, UPDATES, ENHANCEMENTS, OR MODIFICATIONS.
 *
 *****************************************************************************/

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
