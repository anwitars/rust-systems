use crate::config::Config;

/// State of the `cat` command.
/// This struct holds the configuration and any mutable state needed during execution.
pub struct State {
    pub config: Config,

    pub line_number: usize,
    pub at_line_start: bool,
}

impl State {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            line_number: 1,
            at_line_start: true,
        }
    }
}
