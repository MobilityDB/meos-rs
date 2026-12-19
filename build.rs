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

/// The name of this binding, from which #binding_version derives the names of its version pair
const BINDING: &str = "meos-rs";

/// The Rust source of the version pair of this binding under its own name, `meos_rs_version()` and
/// `meos_rs_full_version()`, beside the version pair of the MEOS it links, `meos_version()` and
/// `meos_full_version()`, as MobilityDuck's binding_version writes mobilityduckVersion and
/// PyMEOS-CFFI's version_module writes pymeos_cffi_version: the names from #BINDING lower-cased,
/// each run of characters a Rust name cannot hold read as one underscore, the text they answer
/// "<BINDING> <the crate's version>", the full version followed by the string of
/// meos_full_version.
fn binding_version() -> String {
    let lower: String = BINDING
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    let mut src = String::new();
    for (name, call, what) in [
        ("meos_version", "meos_version", "the version of the MEOS library the crate links"),
        (
            "meos_full_version",
            "meos_full_version",
            "the version of the MEOS library the crate links and of MEOS's dependencies",
        ),
    ] {
        src += &format!(
            "/// Returns {what}, as MEOS's `{call}` answers it.\n\
             pub fn {name}() -> String {{\n\
             \x20   let mut size = 0;\n\
             \x20   let string = unsafe {{ meos_sys::{call}(std::ptr::addr_of_mut!(size)) }};\n\
             \x20   unsafe {{ crate::utils::take_meos_string(string, size) }}.unwrap_or_default()\n\
             }}\n\n"
        );
    }
    src += &format!(
        "/// Returns the version of {BINDING}, its name first, as [`meos_version`] answers MEOS's.\n\
         pub fn {lower}_version() -> String {{\n\
         \x20   format!(\"{BINDING} {{}}\", env!(\"CARGO_PKG_VERSION\"))\n\
         }}\n\n\
         /// Returns the version of {BINDING} followed by the string of [`meos_full_version`]: the\n\
         /// MEOS library it links and MEOS's dependencies.\n\
         pub fn {lower}_full_version() -> String {{\n\
         \x20   format!(\"{{}}, {{}}\", {lower}_version(), meos_full_version())\n\
         }}\n"
    );
    src
}

fn main() {
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    std::fs::write(out.join("version.rs"), binding_version()).expect("OUT_DIR is writable");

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
