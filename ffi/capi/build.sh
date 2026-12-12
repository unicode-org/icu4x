NIGHTLY="${PINNED_CI_NIGHTLY:=nightly-2026-06-01}"

case $TARGET in
    "riscv64-linux-android" | "riscv64gc-unknown-linux-gnu" | "wasm32-unknown-unknown") 
        NO_STD="1" ;;
    *) 
        NO_STD="0" ;;
esac

if [[ "$TYPE" = "static" ]] || [[ $NO_STD == 1 ]]; then
    rustup toolchain install --no-self-update $NIGHTLY --component rust-src
    rustup target add $TARGET --toolchain $NIGHTLY
else
    rustup target add $TARGET
fi

# Explanation of flags:
# -Zunstable-options: enables other unstable flags
# -Cpanic=immediate-abort: removes unwind machinery and associated Debug impls
# -Cforce-unwind-tables=no: drops .eh_frame unwind tables unused with immediate-abort
# -Zlocation-detail=none -Zfmt-debug=none: drops panic file/line strings and Debug impls
# --config=profile.release.opt-level="z": optimize for binary size
# --config=profile.release.lto=true: enable full LTO for cross-crate size optimization
# --config=profile.release.codegen-units=1: generate the code in a single process to enable more opportunities for optimization
# -Zbuild-std=std,panic_abort: rebuild the standard library with panic-abort behavior and our RUSTFLAGS

if [[ "$TYPE" = "static" ]] || [[ $NO_STD == 1 ]]; then
    export RUSTFLAGS="-Zunstable-options -Cpanic=immediate-abort -Cforce-unwind-tables=no -Zlocation-detail=none -Zfmt-debug=none ${RUSTFLAGS:-}"
fi

cargo \
    $( ([[ $TYPE == "static" ]] || [[ $NO_STD == 1 ]]) && echo "+$NIGHTLY" ) \
    "rustc" \
    "-m=$( cd -- "$( dirname -- "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )/Cargo.toml" \
    "--crate-type=$( [[ "$TYPE" == "static" ]] && echo "staticlib" || echo "cdylib" )" \
    "--release" \
    "--config=profile.release.panic=\"abort\"" \
    "--config=profile.release.opt-level=\"z\"" \
    "--config=profile.release.lto=true" \
    "--config=profile.release.codegen-units=1" \
    "--no-default-features" \
    "--features=$( [[ $NO_STD == 1 ]] && echo "libc_alloc,looping_panic_handler" || echo "simple_logger"),$FEATURES" \
    $( [[ $NO_STD = 1 ]] && echo "-Zbuild-std=core,alloc") \
    $( ( [[ $TYPE = "static" ]] || [[ $NO_STD == 1 ]] ) && echo "-Zbuild-std=std,panic_abort" ) \
    "--target=$TARGET" \
    "--" \
    "--emit" "link=$OUT"
