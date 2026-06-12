use clap::Parser;
use memmap2::Mmap;
use std::{
    io::{BufReader, Read, Write},
    path::PathBuf,
};

#[derive(Debug, Parser)]
#[cfg_attr(test, derive(Default))]
struct Cli {
    /// File to read and print to stdout. If not provided, read from stdin.
    file: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();
    let args = RunArgs::new(cli);

    match run(args) {
        Ok(()) => {}
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
}

struct RunArgs<R: Read, W: Write> {
    cli: Cli,
    stdin: R,
    writer: W,
}

impl RunArgs<std::io::Stdin, std::io::StdoutLock<'_>> {
    fn new(cli: Cli) -> Self {
        Self {
            cli,
            stdin: std::io::stdin(),
            writer: std::io::stdout().lock(),
        }
    }
}

fn run<W: Write, R: Read>(mut args: RunArgs<R, W>) -> Result<(), Box<dyn std::error::Error>> {
    match args.cli.file {
        Some(path) => {
            let file =
                std::fs::File::open(path).map_err(|e| format!("Failed to open file: {}", e))?;

            let mmap =
                unsafe { Mmap::map(&file).map_err(|e| format!("Failed to map file: {}", e))? };

            args.writer
                .write_all(&mmap)
                .map_err(|e| format!("Failed to write to stdout: {}", e))?;
        }
        None => {
            let mut reader = BufReader::new(args.stdin);

            std::io::copy(&mut reader, &mut args.writer)
                .map_err(|e| format!("Failed to write to stdout: {}", e))?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    type AnyResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn test_input_file() -> AnyResult {
        let dir = tempdir()?;
        let input_path = dir.path().join("input.txt");
        std::fs::write(&input_path, b"Hello, world!")?;

        let mut output = Vec::new();
        let args = RunArgs {
            cli: Cli {
                file: Some(input_path),
            },
            writer: &mut output,
            stdin: std::io::empty(),
        };

        run(args)?;

        assert_eq!(output, b"Hello, world!" as &[u8]);

        Ok(())
    }

    #[test]
    fn test_input_stdin() -> AnyResult {
        let input_data = b"Hello, stdin!";
        let mut output = Vec::new();
        let args = RunArgs {
            cli: Cli { file: None },
            writer: &mut output,
            stdin: input_data.as_slice(),
        };

        run(args)?;

        assert_eq!(output, input_data as &[u8]);

        Ok(())
    }
}
