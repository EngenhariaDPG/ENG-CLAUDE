#!/bin/bash
# Ligador para x86_64-pc-windows-gnu com build-std: o rustc passa rsbegin.o/rsend.o sem caminho.
D=/usr/lib/rust-1.91/lib/rustlib/x86_64-pc-windows-gnu/lib/self-contained
args=()
for a in "$@"; do
  case "$a" in
    rsbegin.o|rsend.o) args+=("$D/$a") ;;
    *) args+=("$a") ;;
  esac
done
exec x86_64-w64-mingw32-gcc "${args[@]}"
