# syntax=docker/dockerfile:1.27.1@sha256:4edf897a3ffa55b89f906fc8cc78afdb3f1834cc9c7083565e611a8a7d5fe99e
#
# The syntax image is pulled and run by BuildKit in the job that pushes
# to GHCR, so it is pinned by digest like every other build image.
#
# Assembles the release image from the static musl binaries the release
# workflow already cross-compiled. There is deliberately no compiler in
# here: every architecture ships the same bytes as the GitHub Release.

FROM scratch

ARG TARGETARCH
ARG TARGETVARIANT

# dist/ holds samsung-rs-amd64, samsung-rs-arm64 and samsung-rs-armv7;
# ${TARGETARCH}${TARGETVARIANT} resolves to exactly those names.
COPY --chmod=0755 dist/samsung-rs-${TARGETARCH}${TARGETVARIANT} /samsung-rs

LABEL org.opencontainers.image.title="samsung-rs" \
      org.opencontainers.image.description="Control and diagnostics for Samsung displays over RS-232C (MDC and EX-Link)" \
      org.opencontainers.image.source="https://github.com/Screenly-Labs/samsung-rs" \
      org.opencontainers.image.licenses="Apache-2.0"

# Pass the serial port with --device and --target, e.g.
#   docker run --rm --device /dev/ttyUSB0 ghcr.io/screenly-labs/samsung-rs --target /dev/ttyUSB0 status
ENTRYPOINT ["/samsung-rs"]
