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

//! Build MEOS from the MobilityDB submodule as a static library, with every family, as
//! MobilityDB's CI builds it (-DALL=ON). json-c and libh3 are built here from their
//! submodules, libh3 as #main has always built json-c, and PROJ by proj-sys; GDAL, which
//! the RASTER family links, libxml2 and zlib come from the system: no crate exposes a GDAL
//! build to a dependent C build, and the GDAL a MEOS build links is built without GEOS.
//! A GDAL other than the system's is named, as CMake's FindGDAL reads it, by GDAL_ROOT in the
//! environment. MEOS 1.4 links neither GEOS nor GSL.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The C sources this script builds: a submodule moved to another commit rebuilds them
    println!("cargo:rerun-if-changed=source");
    println!("cargo:rerun-if-changed=json-c");
    println!("cargo:rerun-if-changed=h3");

    // Build json-c
    let json_c_path = cmake::Config::new("json-c")
        .define("BUILD_SHARED_LIBS", "OFF")
        .define("BUILD_TESTING", "OFF")
        .build();

    // Build libh3, position-independent as MEOS requires of a static archive
    let h3_path = cmake::Config::new("h3")
        .define("BUILD_SHARED_LIBS", "OFF")
        .define("CMAKE_POSITION_INDEPENDENT_CODE", "ON")
        .define("BUILD_TESTING", "OFF")
        .define("BUILD_BENCHMARKS", "OFF")
        .define("BUILD_FUZZERS", "OFF")
        .define("BUILD_FILTERS", "OFF")
        .define("BUILD_GENERATORS", "OFF")
        .define("ENABLE_DOCS", "OFF")
        .define("ENABLE_FORMAT", "OFF")
        .define("ENABLE_LINTING", "OFF")
        .build();
    let h3_lib_dir = ["lib", "lib64"]
        .iter()
        .map(|d| h3_path.join(d))
        .find(|d| d.join("libh3.a").exists())
        .expect("libh3.a not found in the h3 build");

    let mut config = cmake::Config::new("source");
    config
        .define("MEOS", "ON")
        .define("ALL", "ON")
        .define("BUILD_SHARED_LIBS", "OFF")
        .define("BUILD_TESTING", "OFF")
        .define("H3_INCLUDE_DIR", h3_path.join("include").join("h3"))
        .define("H3_LIBRARY", h3_lib_dir.join("libh3.a"))
        .very_verbose(true);

    // Collect include paths from dependencies
    let mut prefix_paths = vec![
        json_c_path.display().to_string(),
        h3_path.display().to_string(),
    ];

    if let Ok(proj_root) = std::env::var("DEP_PROJ_ROOT") {
        let root_path = std::path::Path::new(&proj_root);
        let include_path = root_path.join("include");
        let lib_path = root_path.join("lib").join("libproj.a");

        config.define("PROJ_INCLUDE_DIRS", include_path);
        config.define("PROJ_LIBRARIES", lib_path);
        prefix_paths.push(proj_root);
    } else if let Ok(proj_include) = std::env::var("DEP_PROJ_INCLUDE") {
        config.define("PROJ_INCLUDE_DIRS", &proj_include);

        // Infer the root from the include directory
        let path = std::path::Path::new(&proj_include);
        if let Some(parent) = path.parent() {
            prefix_paths.push(parent.to_string_lossy().to_string());

            let lib_path = parent.join("lib").join("libproj.a");
            if lib_path.exists() {
                config.define("PROJ_LIBRARIES", lib_path.as_os_str());
            } else {
                let build_lib_path = parent.join("build").join("lib").join("libproj.a");
                if build_lib_path.exists() {
                    config.define("PROJ_LIBRARIES", build_lib_path.as_os_str());
                }
            }
        }
    }

    // CMAKE_PREFIX_PATH is how find_package locates the libraries built above
    config.define("CMAKE_PREFIX_PATH", prefix_paths.join(";"));

    let libmeos = config.build();

    println!("cargo:lib=meos");
    let search_path = libmeos.display().to_string();
    assert!(std::path::Path::new(&search_path).exists());
    println!("cargo:search={}", search_path);

    // Link the static libraries built here
    println!("cargo:rustc-link-search=native={}/lib", json_c_path.display());
    println!("cargo:rustc-link-search=native={}/lib64", json_c_path.display());
    println!("cargo:rustc-link-lib=static=json-c");
    println!("cargo:rustc-link-search=native={}", h3_lib_dir.display());
    println!("cargo:rustc-link-lib=static=h3");

    // and the system libraries MEOS links, GDAL from the directory its install states: the
    // linker of recent Rust on Linux, rust-lld, searches no /usr/local/lib of its own
    println!("cargo:rerun-if-env-changed=GDAL_ROOT");
    for dir in gdal_lib_dirs() {
        println!("cargo:rustc-link-search=native={dir}");
    }
    println!("cargo:rustc-link-lib=dylib=gdal");
    println!("cargo:rustc-link-lib=dylib=xml2");
    println!("cargo:rustc-link-lib=dylib=z");
}

/// The directories holding the GDAL library the build links: `lib` of `GDAL_ROOT` when the
/// environment names one, as CMake's FindGDAL reads it, else the `-L` directories of
/// `gdal-config --libs`; none when neither is there, the linker's own search path then deciding.
/// It probes the installed library as `#detect_meos_via_pkg_config` of `sys/build.rs` probes
/// MEOS, through the configuration program GDAL installs since this crate has no pkg-config
/// dependency, as geos-sys reads `geos-config`.
fn gdal_lib_dirs() -> Vec<String> {
    if let Ok(root) = std::env::var("GDAL_ROOT") {
        return vec![format!("{root}/lib")];
    }
    std::process::Command::new("gdal-config")
        .arg("--libs")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| link_dirs(&String::from_utf8_lossy(&out.stdout)))
        .unwrap_or_default()
}

/// The `-L` directories of a linker command line, in their order.
fn link_dirs(flags: &str) -> Vec<String> {
    flags
        .split_whitespace()
        .filter_map(|flag| flag.strip_prefix("-L"))
        .filter(|dir| !dir.is_empty())
        .map(str::to_owned)
        .collect()
}
