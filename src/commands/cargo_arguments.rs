//! The cargo switches every command that builds takes.

use clap::Args;

use crate::compile::CargoOptions;

#[derive(Args)]
pub struct CargoArguments {
    /// Build the versions Cargo.lock names, and fail if it is out of date
    #[arg(long)]
    pub locked: bool,
}

impl From<&CargoArguments> for CargoOptions {
    fn from(arguments: &CargoArguments) -> Self {
        CargoOptions {
            locked: arguments.locked,
        }
    }
}
