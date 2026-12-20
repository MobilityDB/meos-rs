# meos-rs
[<img alt="github" src="https://img.shields.io/badge/github-meos--rs-8da0cb?&logo=github" height="20">](https://github.com/MobilityDB/meos-rs)
[<img alt="crates.io" src="https://img.shields.io/crates/v/meos.svg?&logo=rust" height="20">](https://crates.io/crates/meos)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-meos-66c2a5?&logo=docs.rs" height="20">](https://docs.rs/meos)

**meos-rs** is a Rust library providing bindings for the [MEOS](https://libmeos.org/) C library, designed for spatiotemporal data management and analysis. It enables handling of temporal and spatial data, making it ideal for applications that need to work with moving objects, trajectories, and time-varying geographical data.

It supports MEOS 1.4

## Overview

The primary goal of this library is to facilitate the creation and manipulation of temporal types, such as time-stamped geographic points, sequences, and numeric values. These temporal data structures can be used for various use cases including:

- **Tracking Movement:** Efficiently manage and analyze the movement of objects (e.g., vehicles, ships, animals) over time.
- **Spatiotemporal Queries**:
    - **Distance Calculations:** Compute the shortest distance between trajectories, which can be useful for determining when two moving objects were closest to each other.
    - **Time-Weighted Averages:** Analyze time-dependent data, like averaging speeds or temperatures over a period.
    - **Intersection Queries:** Check if a trajectory passes through specific points or regions, enabling location-based analysis of movement.

This library provides access to advanced spatiotemporal data handling capabilities of MEOS while maintaining Rust’s memory safety, concurrency, and performance benefits.

## Installation

Add the following dependency to your `Cargo.toml`:

```toml
[dependencies]
meos = "0.4"
```

This requires MEOS 1.4 to be installed on your system. Follow the [installation instructions](https://github.com/MobilityDB/MobilityDB/?tab=readme-ov-file#requirements) on the MEOS website.

The cell types `H3Index`, `Quadbin` and `S2Cell` need a MEOS built with `-DH3=ON -DQUADBIN=ON -DS2CELL=ON`, which MEOS leaves off by default. A program that doesn't use them builds against a MEOS without them.

Alternatively, enable the `bundled` feature to build MEOS and its dependencies from source:

```toml
meos = { version = "0.4", features = ["bundled"] }
```

This requires the following build tools and libraries, and a GDAL built without GEOS
(see [sys/README.md](./sys/README.md)):

```bash
# Debian/Ubuntu
apt-get install cmake clang libclang-dev pkg-config sqlite3 libsqlite3-dev libproj-dev libxml2-dev zlib1g-dev
```

And the git submodules must be initialized:

```bash
git submodule update --init --recursive
```

See [sys/README.md](./sys/README.md) for more details and options.

## Key Features

The library offers a range of temporal data types, including:

- **Temporal Geometric Points (`TGeomPoint`):** These represent geometric points that change over time (e.g., location data of moving objects).
- **Temporal Float (`TFloat`):** These store numeric values associated with time, such as speed or temperature over time.
- **Temporal Boolean (`TBool`):** Represents true/false values that vary over time, useful for tracking binary states such as whether an object is within a specific area at given times.

The type hierarchy is the following, the main types (`TGeomPoint`, `TFloat`, etc.) are enums that encapsulate the different kinds of temporal subtypes, **Instant**, **Sequence**, and **SequenceSet**, to learn more about these, refer to the [`meos` documentation](https://libmeos.org/documentation/datamodel/). Users can almost seamlessly use either the enums or the concrete structs (e.g. `TGeomPointSequence`). Some users may benefit from using the concrete structs since more concrete types can be inferred in some functions.

The grid cells `H3Index`, `Quadbin` and `S2Cell` are values of their own, each held by value as the `u64` of its index: each reads its text through `FromStr` and writes it through `Display`, and reads and writes its WKB (`from_wkb`, `as_wkb`) and hex-encoded WKB (`from_hexwkb`, `as_hexwkb`).

## Usage example

You can check more examples in the `examples/` directory.

### Constructing trajectories from text:

```rust
use meos::{meos_initialize, TGeomPoint};

meos_initialize();

let trajectory: TGeomPoint = "[POINT(1 1)@2000-01-01 08:00, POINT(2 2)@2000-01-01 08:01]".parse().unwrap();
```

### Constructing trajectories from a list of pairs (point, timestamp):

```rust
    use chrono::{DateTime, TimeZone, Utc};
    use geos::Geometry;
    use meos::{meos_initialize, TGeomPointSequence};

    meos_initialize();

    let geometries_with_time: Vec<(Geometry, DateTime<Utc>)> = vec![
        (
            Geometry::new_from_wkt("POINT(1 1)").unwrap(),
            Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap(),
        ),
        (
            Geometry::new_from_wkt("POINT(3 2)").unwrap(),
            Utc.with_ymd_and_hms(2020, 1, 1, 0, 1, 0).unwrap(),
        ),
        (
            Geometry::new_from_wkt("POINT(3 3)").unwrap(),
            Utc.with_ymd_and_hms(2020, 1, 1, 0, 2, 0).unwrap(),
        ),
    ];

    let tpoint: TGeomPointSequence = geometries_with_time.into_iter().collect();

    println!("{tpoint:?}");
```

### Get the shortest distance ever between two temporal points

```rust
use meos::{meos_initialize, TGeomPoint, TGeoTrait};

meos_initialize();

let tpoint1: TGeomPoint =
    "[Point(0 0 0)@2001-01-01, Point(1 1 1)@2001-01-03, Point(0 0 0)@2001-01-05)"
        .parse()
        .unwrap();
let tpoint2: TGeomPoint =
    "[Point(2 0 0)@2001-01-02, Point(1 1 1)@2001-01-04, Point(2 2 2)@2001-01-06)"
        .parse()
        .unwrap();

let distance = tpoint1.nearest_approach_distance(&tpoint2).unwrap();
println!("{distance}"); // Prints 0.5
```

### Check if a trajectory ever goes through a point (using `geos`)

```rust
use geos::Geometry;
use meos::{meos_initialize, TGeomPoint, Temporal};

meos_initialize();

let trajectory: TGeomPoint = "[Point(0 0 0)@2001-01-01, Point(2 2 2)@2001-01-05)"
    .parse()
    .unwrap();
let geom = Geometry::new_from_wkt("Point (1 1 1)").expect("Invalid geometry");

println!(
    "Does go through `geom`: {}",
    trajectory.ever_eq_value(&geom).unwrap()
); // `true`
```

## Multithreading
Right now it should only be used in single-threaded applications. In the foreseeable future this could change.

## Build

This crate links dynamically to your system-installed `meos`, or can build it from source via the `bundled` feature. See [sys/README.md](./sys/README.md) for more information.

## Generated classes

The set, span, span-set and box classes (`IntSet`, `BigIntSet`, `FloatSet`, `DateSet`, `TsTzSet`,
`TextSet`, `JsonbSet`, `IntSpan`, `BigIntSpan`, `FloatSpan`, `DateSpan`, `TsTzSpan` and their span
sets, `TBox`, `STBox` and `TPCBox`) are generated from the MEOS-API catalog by `tools/objectgen.py`, as the other
MEOS bindings generate theirs: one method per function the catalog's object model assigns to
the class, named after its SQL function in chapter 18 of the MobilityDB manual in snake case
(`lower_inc`, `as_hexwkb`, `to_spanset`). An operation over several operand types is one method
bound by its trait in `meos::ops`, so `span.contains(2.0)` and `span.contains(&other)` both
resolve; an answer MEOS may not give is an `Option`; and `Display` writes the value as the
output function of its SQL type writes it. `tools/objectgen-ledger.txt` lists every
member of these classes with its fate: generated, or the reason the generator leaves it out.
Regenerate with

```bash
python3 tools/objectgen.py path/to/meos-idl.json
```

or with `tools/refresh-from-master.sh`, which derives the catalog; CI compares the committed
classes with the generator's output over the catalog of the pinned MobilityDB commit. The traits
of meos 0.3.0 (`Collection`, `Span`, `SpanSet`, `Box`) stay implemented for these classes; where a
generated method takes the name of a trait method with other parameters (`shift_scale` takes
both values, `DateSpan::shift` takes days), the trait method is reached through its trait,
`Span::shift_scale(&span, Some(delta), None)`.

The temporal types (`TBool`, `TText`, `TInt`, `TFloat`, `TGeomPoint`, `TGeogPoint`, `TGeometry`,
`TGeography`, each an enum over its `Instant`, `Sequence` and `SequenceSet` structs) are the
crate's, and the generator gives each of them the members the catalog assigns its family and the
family's ancestors (`TFloat` those of `TFloat`, `TNumber` and `Temporal`), and each struct the
members of its subtype class (`TFloatInstant` those of `TFloatInst` and `TInstant`). A member
answering a temporal value answers the family's enum, or its struct where MEOS answers an
instant, a sequence or a sequence set (`start_sequence`, `sequences`); a geometry is a
`geos::Geometry`, and the members taking or answering one come with the `geos` feature.

A name a trait of the crate gives a temporal type stays the trait's, so a call of meos 0.3.0
resolves as before; `tools/crate-methods.txt` lists those names. A method of meos 0.3.0 that
calls one MEOS function, which the catalog names otherwise, is the old name of that member: it
is deprecated with a note naming the member (`start_timestamp` is `start_timestamptz`,
`temporal_eq` is `teq`, `time_weighted_average` is `tw_avg`, `is_lower_inclusive` is
`lower_inc`) and stays for one release, as the names of PyMEOS 1.3.0 stay in PyMEOS. The
member is deprecated on its trait where every type of the trait names the same member; where
the types disagree (`is_left` is `left` for numbers and `before` for time spans), the trait
keeps the name. A type whose member of that name calls another MEOS function disagrees too,
unless both are position operations, which compare one dimension of the bounding box whatever
its family (`is_before` is `before` for numbers too, while `adjacent` of a number compares
values and times where `is_temporally_adjacent` compares times). `tools/renames.txt` lists every method of the traits with its fate: the
catalog's name, deprecated for a member, or the crate's own and why. `tools/renames.py`
writes both files and the deprecations from the crate's macro expansion:

```bash
RUSTC_BOOTSTRAP=1 cargo rustc --lib --profile=check -- -Zunpretty=expanded > expanded.rs
python3 tools/renames.py expanded.rs path/to/meos-idl.json --apply
python3 tools/objectgen.py path/to/meos-idl.json
```

and CI checks that the committed files and deprecations are the tool's output.

## Contributing

A class or member missing from the generated classes is added to the catalog or to the generator,
never written by hand beside them.

All added features needs to be tested and this being a C wrapper, CI runs the unit tests and examples under valgrind
to check that no bugs / memory leaks are lurking.

## Acknowledgments
This wrapper has been deeply influenced by the Rust wrapper of [`geos`](https://github.com/georust/geos)
