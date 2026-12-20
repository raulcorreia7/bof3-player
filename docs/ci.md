# CI runners

CI runs on self-hosted Linux x64 runners selected through repository variables. GitHub-hosted
runners are only a fallback for untrusted fork pull requests.

## Runner policy

- CI runs on `pull_request` labeled `ci` or `full-ci`, on `workflow_dispatch`, and through reusable
  `workflow_call` (used by `release.yml`). Trusted runs use `vars.SELF_HOSTED_LINUX_RUNNER`; an
  unset variable skips the job instead of falling back silently to GitHub-hosted.
- Pull requests from forks run on `ubuntu-24.04` and never reach a self-hosted runner.
- Third-party actions stay pinned to a full commit SHA.

## Self-hosted environment

The self-hosted Linux x64 image provides a preinstalled Rust 1.100 toolchain with `rustfmt`,
`clippy` and `cargo-deny`, plus the system audio, Wayland, X11/XCB and Vulkan development libraries.
Workflows skip `apt-get`, `Swatinem/rust-cache`, `rustup` stable updates and the `cargo-deny` action
on `runner.environment == 'self-hosted'`; the hygiene job runs `cargo deny check` directly.
Persistent Cargo caches keep builds warm.

The `msrv` job still installs the workspace `rust-version` with rustup so the minimum supported Rust
version is exercised as before.

## Release targets

`release.yml` builds `linux-x86_64` on `SELF_HOSTED_LINUX_RUNNER` and `linux-aarch64` on
`SELF_HOSTED_LINUX_ARM64_RUNNER`. The draft release job runs only when both variables are configured
and both builds succeed.
