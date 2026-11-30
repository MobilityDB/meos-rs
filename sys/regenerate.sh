#!/usr/bin/env bash
# This MobilityDB code is provided under The PostgreSQL License.
# Copyright (c) 2020-2026, Université libre de Bruxelles and MobilityDB
# contributors
#
# Permission to use, copy, modify, and distribute this software and its
# documentation for any purpose, without fee, and without a written
# agreement is hereby granted, provided that the above copyright notice and
# this paragraph and the following two paragraphs appear in all copies.
#
# IN NO EVENT SHALL UNIVERSITE LIBRE DE BRUXELLES BE LIABLE TO ANY PARTY FOR
# DIRECT, INDIRECT, SPECIAL, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, INCLUDING
# LOST PROFITS, ARISING OUT OF THE USE OF THIS SOFTWARE AND ITS DOCUMENTATION,
# EVEN IF UNIVERSITE LIBRE DE BRUXELLES HAS BEEN ADVISED OF THE POSSIBILITY
# OF SUCH DAMAGE.
#
# UNIVERSITE LIBRE DE BRUXELLES SPECIFICALLY DISCLAIMS ANY WARRANTIES,
# INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY
# AND FITNESS FOR A PARTICULAR PURPOSE. THE SOFTWARE PROVIDED HEREUNDER IS ON
# AN "AS IS" BASIS, AND UNIVERSITE LIBRE DE BRUXELLES HAS NO OBLIGATIONS TO
# PROVIDE MAINTENANCE, SUPPORT, UPDATES, ENHANCEMENTS, OR MODIFICATIONS.

# regenerate.sh — rewrite sys/prebuilt-bindings/meos.rs with the pinned bindgen over the MEOS
# headers of one libmeos install:
#
#   sys/regenerate.sh <libmeos-prefix> [<meos-idl.json>]
#
# The catalog defaults to sys/meos-idl.json when that file is there, where tools/refresh.conf's
# CATALOG_DEST stages it.
#
# With the MEOS-API catalog, allowlist.py first rewrites sys/wrapper.h and sys/allowlist.txt from
# it, and catalog_docs.py gives each function the doc the catalog states for it, which MEOS writes
# in its .c files, where bindgen does not read. Without the catalog, bindgen runs over the committed
# wrapper.h and allowlist.txt alone, so the build needs only the Rust toolchain, and the functions
# carry no doc. The crate's own `bindgen` feature runs bindgen, as a build against the installed
# headers does, and the result becomes the committed FFI every other build includes.
set -euo pipefail

if [ $# -lt 1 ] || [ $# -gt 2 ]; then
  echo "usage: $0 <libmeos-prefix> [<meos-idl.json>]" >&2
  exit 2
fi
PREFIX="$1"
REPO="$(cd "$(dirname "$0")/.." && pwd)"
CATALOG="${2:-}"
if [ -z "$CATALOG" ] && [ -f "$REPO/sys/meos-idl.json" ]; then
  CATALOG="$REPO/sys/meos-idl.json"
fi
TARGET="$REPO/target/regenerate"

if [ -n "$CATALOG" ]; then
  python3 "$REPO/sys/allowlist.py" "$CATALOG" "$PREFIX/include" "$REPO/sys"
fi
rm -rf "$TARGET"
PKG_CONFIG_LIBDIR="$PREFIX/lib/pkgconfig" \
  cargo build --manifest-path "$REPO/sys/Cargo.toml" --features bindgen --target-dir "$TARGET"
# Cargo writes a build script's output to build/<package>-<hash>/out, and to
# build/<package>/<hash>/out since its newer build-directory layout.
mapfile -t OUT < <(find "$TARGET" \( -path '*/build/meos-sys-*/out/bindings.rs' -o -path '*/build/meos-sys/*/out/bindings.rs' \))
if [ "${#OUT[@]}" -ne 1 ]; then
  echo "expected one bindings.rs under $TARGET, found ${#OUT[@]}" >&2
  exit 1
fi
mkdir -p "$REPO/sys/prebuilt-bindings"
cp "${OUT[0]}" "$REPO/sys/prebuilt-bindings/meos.rs"
if [ -n "$CATALOG" ]; then
  python3 "$REPO/sys/catalog_docs.py" "$CATALOG" "$REPO/sys/prebuilt-bindings/meos.rs"
fi
# The bindings open with the licence banner of the root LICENSE, one empty line after, as
# allowlist.py writes wrapper.h
{ python3 "$REPO/sys/license_banner.py"; echo; cat "$REPO/sys/prebuilt-bindings/meos.rs"; } \
  > "$TARGET/meos.rs"
mv "$TARGET/meos.rs" "$REPO/sys/prebuilt-bindings/meos.rs"
echo "wrote sys/prebuilt-bindings/meos.rs"
