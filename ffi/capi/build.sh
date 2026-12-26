NIGHTLY="${PINNED_CI_NIGHTLY:=nightly-2026-06-01}"

case $TARGET in
    "riscv64-linux-android" | "riscv64gc-unknown-linux-gnu" | "wasm32-unknown-unknown") 
        NO_STD="1" ;;
    *) 
        NO_STD="0" ;;
esac

STRIP_COMPILER_BUILTINS="0"
if [[ "$TYPE" = "static" ]]; then
    # Strip bundled compiler_builtins objects from non-Windows native static
    # archives so they do not shadow libm or collide with host runtime symbols
    # (e.g. __muloti4 on iOS). Windows MSVC does not provide 128-bit integer
    # builtins such as __udivti3 and __umodti3, so keep compiler_builtins there.
    case $TARGET in
        wasm32-* | *-windows-*) ;;
        *) STRIP_COMPILER_BUILTINS="1" ;;
    esac
fi

if [[ "$TYPE" = "static" ]] || [[ $NO_STD == 1 ]]; then
    COMPONENTS=(--component rust-src)
    if [[ $STRIP_COMPILER_BUILTINS == 1 ]]; then
        COMPONENTS+=(--component llvm-tools)
    fi
    rustup toolchain install --no-self-update $NIGHTLY "${COMPONENTS[@]}"
    rustup target add $TARGET --toolchain $NIGHTLY
else
    rustup target add $TARGET
fi

# Explanation of flags:
# -Zunstable-options: enables other unstable flags
# -Cpanic=immediate-abort: removes unwind machinery and associated Debug impls
# -Cforce-unwind-tables=no: drops .eh_frame unwind tables unused with immediate-abort (skipped on targets that require unwind tables)
# -Zlocation-detail=none -Zfmt-debug=none: drops panic file/line strings and Debug impls
# --config=profile.release.lto=true: enable full LTO for cross-crate size optimization
# --config=profile.release.codegen-units=1: generate the code in a single process to enable more opportunities for optimization
# -Zbuild-std=core,alloc: rebuild core and alloc for no_std targets with our RUSTFLAGS
# -Zbuild-std=std,panic_abort: rebuild the standard library with panic-abort behavior and our RUSTFLAGS

if [[ "$TYPE" = "static" ]] || [[ $NO_STD == 1 ]]; then
    EXTRA_RUSTFLAGS="-Zunstable-options -Cpanic=immediate-abort -Zlocation-detail=none -Zfmt-debug=none"
    # Windows and Cygwin targets require unwind tables, so rustc rejects -Cforce-unwind-tables=no.
    case $TARGET in
        *-windows-* | *-cygwin) ;;
        *) EXTRA_RUSTFLAGS="$EXTRA_RUSTFLAGS -Cforce-unwind-tables=no" ;;
    esac
    export RUSTFLAGS="$EXTRA_RUSTFLAGS${RUSTFLAGS:+ $RUSTFLAGS}"
fi

# wasm32 unconditionally declares `extern crate std as rust_std` in ffi/capi/src/lib.rs.
BUILD_STD=""
if [[ $NO_STD == 1 ]] && [[ $TARGET != wasm32-* ]]; then
    BUILD_STD="-Zbuild-std=core,alloc"
elif [[ "$TYPE" == "static" ]] || [[ $NO_STD == 1 ]]; then
    BUILD_STD="-Zbuild-std=std,panic_abort"
fi

cargo \
    $( ([[ $TYPE == "static" ]] || [[ $NO_STD == 1 ]]) && echo "+$NIGHTLY" ) \
    "rustc" \
    "-m=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )/Cargo.toml" \
    "--crate-type=$( [[ "$TYPE" == "static" ]] && echo "staticlib" || echo "cdylib" )" \
    "--release" \
    "--config=profile.release.panic=\"abort\"" \
    "--config=profile.release.lto=true" \
    "--config=profile.release.codegen-units=1" \
    "--no-default-features" \
    "--features=$( [[ $NO_STD == 1 ]] && echo "libc_alloc,looping_panic_handler" || echo "simple_logger"),$FEATURES" \
    ${BUILD_STD:+"$BUILD_STD"} \
    "--target=$TARGET" \
    "--" \
    "--emit" "link=$OUT" || exit $?

if [[ $STRIP_COMPILER_BUILTINS == 1 ]]; then
    SYSROOT="$(rustc "+$NIGHTLY" --print sysroot | tr -d '\r')" || exit $?
    HOST="$(rustc "+$NIGHTLY" -vV | tr -d '\r' | sed -n 's/^host: //p')" || exit $?
    LLVM_AR="$SYSROOT/lib/rustlib/$HOST/bin/llvm-ar"
    if [[ -x "$LLVM_AR.exe" ]]; then
        LLVM_AR="$LLVM_AR.exe"
    fi
    MEMBERS="$("$LLVM_AR" t "$OUT" | tr -d '\r')" || exit $?
    COMPILER_BUILTINS=()
    while IFS= read -r member; do
        if [[ -n "$member" ]]; then
            COMPILER_BUILTINS+=("$member")
        fi
    done < <(printf '%s\n' "$MEMBERS" | grep -E '^compiler_builtins-.*\.(o|obj)$' || true)
    if [[ ${#COMPILER_BUILTINS[@]} -gt 0 ]]; then
        "$LLVM_AR" d "$OUT" "${COMPILER_BUILTINS[@]}" || exit $?
    fi
fi
