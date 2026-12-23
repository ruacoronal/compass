# Derleme ortami: `. ./env.sh`
TOOLS="${COMPASS_TOOLS:-$HOME/.pusula-tools}"
if [ -d "$TOOLS/mingw64/bin" ]; then export PATH="$TOOLS/mingw64/bin:$PATH"; fi
if [ -d "$TOOLS/jdk/bin" ]; then export JAVA_HOME="$TOOLS/jdk" PATH="$TOOLS/jdk/bin:$PATH"; fi
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
# Android cekirdegi bionic ile derlenir: statik musl ikilisini uygulama seccomp filtresi oldurur.
N="$(ls -d "$TOOLS"/ndk/toolchains/llvm/prebuilt/*/bin 2>/dev/null | head -1)"
if [ -n "$N" ]; then
  X=""; if command -v cygpath >/dev/null; then N="$(cygpath -m "$N")"; X=.cmd; fi
  export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$N/aarch64-linux-android26-clang$X"
  export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$N/x86_64-linux-android26-clang$X"
fi
