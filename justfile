# `just jobs=N <recipe>` caps build and test parallelism for that run; unset leaves CARGO_BUILD_JOBS and
# NEXTEST_TEST_THREADS as inherited.
jobs := ""
export CARGO_BUILD_JOBS := if jobs != "" { jobs } else { env_var_or_default('CARGO_BUILD_JOBS', num_cpus()) }
export NEXTEST_TEST_THREADS := if jobs != "" { jobs } else { env_var_or_default('NEXTEST_TEST_THREADS', 'num-cpus') }

# List all recipes
default:
    @just --list

# The tests. `just test`: all of them. `just test --changed`: only the crates changed against main and their dependents
# (falls back to all of them where `changedtests` is not installed).
test *flags:
    {{ if flags == "--changed" { "if command -v changedtests >/dev/null; then changedtests run; else " + just_executable() + " test-all; fi" } else { just_executable() + " test-all " + flags } }}

# Every test, then the doctests, then every crate built for a target without std
test-all *args:
    cargo nextest run --workspace --no-tests=pass {{ args }}
    cargo test --workspace --doc
    just check-no-std

# The crates build for a bare-metal target: no_std holds (needs the thumbv7em-none-eabihf target of rust-toolchain.toml)
check-no-std:
    cargo check --workspace --lib --target thumbv7em-none-eabihf

# spirit_level: rustfmt, Clippy and the other checks in one report
lint:
    spl check

# A library has nothing to put on PATH: builds it with the deploy profile, as a dependent's release build would
install:
    cargo build --profile deploy --locked --workspace

# Bring this checkout up to main and build it: refuses on local changes
deploy:
    test -z "$(git status --porcelain)" || { git status --short; echo "local changes: commit or drop them first"; exit 1; }
    git pull --ff-only
    just install
