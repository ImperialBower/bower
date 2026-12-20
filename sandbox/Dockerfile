# The sandbox image (EPIC-30): what `--runner sandbox` runs a book's commands in.
#
# Built locally by `make sandbox-image` as `bower-sandbox:<bower version>`.
# bower never pulls or publishes it. It holds rustup, a C linker, git and make,
# and no toolchain: toolchains and crates live in the sandbox cache, mounted at
# /opt/rustup and /opt/cargo (writable for the fetch pass, read-only for the
# run pass).
#
# Every input is pinned: the base by digest (Dependabot's docker ecosystem
# bumps it), rustup-init by version and sha256. The file is named Dockerfile,
# not Containerfile, because Dependabot reads only the first name; podman and
# docker both find it without -f.
FROM docker.io/library/debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c

ARG RUSTUP_VERSION=1.29.4
ARG RUSTUP_SHA256_AMD64=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
ARG RUSTUP_SHA256_ARM64=62688ed6e38d7331725d3d7d6029811188350be85d74f07f6edf22929a8a9125

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      ca-certificates curl gcc libc6-dev git make pkg-config \
 && rm -rf /var/lib/apt/lists/*

# rustup-init and rustup are one binary that picks its role from the name it
# was run by, so installing it as `rustup` needs no setup run and leaves no
# home directory behind. The links are rustup's proxies: `cargo` run through
# one resolves the toolchain from RUSTUP_HOME and rust-toolchain.toml, as on
# the host.
RUN set -eu; \
    arch=$(dpkg --print-architecture); \
    case "$arch" in \
      amd64) triple=x86_64-unknown-linux-gnu;  sum=$RUSTUP_SHA256_AMD64 ;; \
      arm64) triple=aarch64-unknown-linux-gnu; sum=$RUSTUP_SHA256_ARM64 ;; \
      *) echo "sandbox image: no rustup-init pin for $arch" >&2; exit 1 ;; \
    esac; \
    curl -fsSL -o /tmp/rustup-init \
      "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/${triple}/rustup-init"; \
    echo "${sum}  /tmp/rustup-init" | sha256sum -c -; \
    install -m 0755 /tmp/rustup-init /usr/local/bin/rustup; \
    rm /tmp/rustup-init; \
    for proxy in cargo rustc rustdoc cargo-clippy clippy-driver rustfmt cargo-fmt; do \
      ln -s rustup "/usr/local/bin/$proxy"; \
    done

ENV RUSTUP_HOME=/opt/rustup \
    CARGO_HOME=/opt/cargo \
    PATH=/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin
