use crate::{config::Config, engine::state::State};
use memmap2::Mmap;
use std::io::{BufReader, Read, Write};

const STDIN_BUFFER_SIZE: usize = 8192;

/// Arguments for the `run` function, parameterized over input and output types for easier testing.
pub struct RunArgs<R: Read, W: Write> {
    pub config: Config,
    pub stdin: R,
    pub writer: W,
}

impl RunArgs<std::io::Stdin, std::io::StdoutLock<'_>> {
    pub fn new(config: Config) -> Self {
        // by default, use the actual stdin and stdout for the command
        // as only during testing we will override these with in-memory buffers
        Self {
            config,
            stdin: std::io::stdin(),
            writer: std::io::stdout().lock(),
        }
    }
}

pub fn run<W: Write, R: Read>(mut args: RunArgs<R, W>) -> Result<(), Box<dyn std::error::Error>> {
    // Normalize the configuration to ensure consistent behavior.
    args.config.normalize();

    let mut state = State::new(args.config);

    if let Some(ref file) = state.config.file {
        let file = std::fs::File::open(file)?;
        let mmap = unsafe { Mmap::map(&file)? };
        process_input(&mmap, &mut args.writer, &mut state)?;
    } else {
        let mut reader = BufReader::new(args.stdin);
        let mut buffer = [0u8; STDIN_BUFFER_SIZE];

        loop {
            let bytes_read = reader.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }

            process_input(&buffer[..bytes_read], &mut args.writer, &mut state)?;
        }
    }

    Ok(())
}

fn process_input<W: Write>(
    input: &[u8],
    writer: &mut W,
    state: &mut State,
) -> Result<(), Box<dyn std::error::Error>> {
    for &byte in input {
        if state.config.line_numbers && state.at_line_start {
            write!(writer, "{:>6}\t", state.line_number)?;
        }

        if state.config.show_ends && byte == b'\n' {
            writer.write_all(b"$")?;
        }

        if state.config.show_tabs && byte == b'\t' {
            writer.write_all(b"^I")?;
            continue; // skip writing the actual tab character
        }

        if state.config.show_nonprinting
            && (byte < 0x20 || byte == 0x7F)
            && byte != b'\n'
            && byte != b'\t'
        {
            // For non-printing characters, we can represent them in a visible format.
            // For simplicity, we'll use the caret notation for control characters.
            let visible = if byte == 0x7F {
                "^?".to_string()
            } else {
                format!("^{}", (byte + 64) as char)
            };
            writer.write_all(visible.as_bytes())?;
            continue; // skip writing the actual non-printing character
        }

        writer.write_all(&[byte])?;

        if byte == b'\n' {
            state.line_number += 1;
            state.at_line_start = true;
        } else {
            state.at_line_start = false;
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
            config: Config {
                file: Some(input_path),
                ..Default::default()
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
            config: Config::default(),
            writer: &mut output,
            stdin: input_data.as_slice(),
        };

        run(args)?;

        assert_eq!(output, input_data as &[u8]);

        Ok(())
    }

    #[test]
    fn test_line_numbers() -> AnyResult {
        let input_data = b"Line 1\nLine 2\nLine 3";
        let mut output = Vec::new();
        let args = RunArgs {
            config: Config {
                line_numbers: true,
                ..Default::default()
            },
            writer: &mut output,
            stdin: input_data.as_slice(),
        };

        run(args)?;

        let expected_output = b"     1\tLine 1\n     2\tLine 2\n     3\tLine 3";
        assert_eq!(output, expected_output as &[u8]);

        Ok(())
    }

    #[test]
    fn test_show_ends() -> AnyResult {
        let input_data = b"Line 1\nLine 2\nLine 3";
        let mut output = Vec::new();
        let args = RunArgs {
            config: Config {
                show_ends: true,
                ..Default::default()
            },
            writer: &mut output,
            stdin: input_data.as_slice(),
        };

        run(args)?;

        let expected_output = b"Line 1$\nLine 2$\nLine 3";
        assert_eq!(output, expected_output as &[u8]);

        Ok(())
    }

    #[test]
    fn test_show_tabs() -> AnyResult {
        let input_data = b"Column1\tColumn2\tColumn3";
        let mut output = Vec::new();
        let args = RunArgs {
            config: Config {
                show_tabs: true,
                ..Default::default()
            },
            writer: &mut output,
            stdin: input_data.as_slice(),
        };

        run(args)?;

        let expected_output = b"Column1^IColumn2^IColumn3";
        assert_eq!(output, expected_output as &[u8]);

        Ok(())
    }

    #[test]
    fn test_show_nonprinting() -> AnyResult {
        let input_data = b"Hello\x01World\x7F!";
        let mut output = Vec::new();
        let args = RunArgs {
            config: Config {
                show_nonprinting: true,
                ..Default::default()
            },
            writer: &mut output,
            stdin: input_data.as_slice(),
        };

        run(args)?;

        let expected_output = b"Hello^AWorld^?!"; // \x01 is ^A and \x7F is ^?
        assert_eq!(output, expected_output as &[u8]);

        Ok(())
    }
}
