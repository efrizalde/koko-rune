//! Dev-only parity tooling for koko-rune. Never shipped: the
//! app (`src/`) is pure Rust, and this crate only scores /
//! composes parity snaps and serves the seeded fake daemon
//! for v1 reference captures (`tools/refs/`).
//!
//!   cargo run -p xtask -- compare REF NEW [--region=X0,Y0,X1,Y1]
//!   cargo run -p xtask -- side-by-side REF_L REF_D NEW_L NEW_D OUT.png
//!   cargo run -p xtask -- fakedaemon [port] [profile]
//!   cargo run -p xtask -- manifest-sidebar OUT_DIR V1_REV
//!   cargo run -p xtask -- manifest-r2 OUT_ROOT V1_REV
//!   cargo run -p xtask -- manifest-dock OUT_ROOT V1_REV
//!   cargo run -p xtask -- manifest-r4 OUT_ROOT V1_REV
//!   cargo run -p xtask -- manifest-r5 OUT_ROOT V1_REV
//!   cargo run -p xtask -- manifest-v052 OUT_ROOT V1_REV

mod parity;
mod seed;
mod seed_dock;
mod seed_r4;
mod seed_r5;
mod seed_v052;
mod server;

use std::process::ExitCode;

fn run() -> Result<(), parity::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, rest) = args
        .split_first()
        .ok_or("usage: xtask <compare|side-by-side|fakedaemon|manifest-sidebar|manifest-r2|manifest-dock|manifest-r4|manifest-r5|manifest-v052> ...")?;
    match cmd.as_str() {
        "compare" => parity::compare(rest),
        "side-by-side" => parity::side_by_side(rest),
        "fakedaemon" => server::fakedaemon(rest),
        "manifest-sidebar" => parity::manifest_sidebar(rest),
        "manifest-r2" => parity::manifest_r2(rest),
        "manifest-dock" => parity::manifest_dock(rest),
        "manifest-r4" => parity::manifest_r4(rest),
        "manifest-r5" => parity::manifest_r5(rest),
        "manifest-v052" => parity::manifest_v052(rest),
        other => Err(format!("unknown command {other:?}").into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
