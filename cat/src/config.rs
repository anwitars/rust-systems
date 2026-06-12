use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
#[cfg_attr(test, derive(Default))]
pub struct Config {
    /// File to read and print to stdout. If not provided, read from stdin.
    pub file: Option<PathBuf>,

    /// Print line numbers before each line of output.
    #[clap(long = "number", short = 'n')]
    pub line_numbers: bool,

    /// Display a `$` at the end of each line.
    #[clap(long, short = 'E')]
    pub show_ends: bool,

    /// Display tabs as `^I`.
    #[clap(long, short = 'T')]
    pub show_tabs: bool,

    /// Display non-printing characters in a visible format.
    #[clap(long, short = 'v')]
    pub show_nonprinting: bool,

    /// Show all non-printing characters, tabs, and line ends.
    /// This is a shorthand for `-vET`.
    #[clap(long, short = 'A')]
    pub show_all: bool,
}

impl Config {
    pub fn normalize(&mut self) {
        if self.show_all {
            self.show_nonprinting = true;
            self.show_tabs = true;
            self.show_ends = true;
        }
    }
}
