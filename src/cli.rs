use clap::Parser;

/// A Terminal-based system monitor.
#[derive(Debug, Parser)]
#[command(
    name = "pulse",
    version,
    about = "A real-time system monitor build with Rust"
)]
pub struct Cli {
    /// How frequently system metrics should refresh, in milliseconds.
    #[arg(
        short,
        long,
        default_value_t = 1000,
        value_parser = clap::value_parser!(u64).range(250..=60_000)
    )]
    pub refresh_interval: u64,
}
