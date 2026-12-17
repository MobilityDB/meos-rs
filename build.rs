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

fn main() {
    // When the `bundled` feature is active, meos-sys emits the path to spatial_ref_sys.csv
    // via `cargo:spatial_ref_sys_csv`. Cargo exposes this to dependent crates as
    // DEP_MEOSSYS_SPATIAL_REF_SYS_CSV. We re-emit it as a compile-time env var so
    // `meos_initialize` can call `meos_set_spatial_ref_sys_csv` with the correct path,
    // avoiding the need to copy the file to /usr/local/share/ (which requires extra permissions in CI).

    // TL;DR: To make CI work
    if let Ok(path) = std::env::var("DEP_MEOS_SPATIAL_REF_SYS_CSV") {
        println!("cargo:rustc-env=MEOS_SPATIAL_REF_SYS_CSV={path}");
    }
}
