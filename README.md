# Collection of systems written or reimplemented in Rust

A learning focused reimplementation of various utility software, such as those found in GNU Coreutils.
The goal is to understand how these utilities work, and to gain experience by implementing them.

## Utilities reimplemented so far

### cat

The `cat` utility reads files or stdin sequentially, writing them to standard output.
It also features options for numbering lines, showing non-printing characters, and more.

#### Technical pillars

- **Low-allocation design**: Minimizes heap allocations by using fixed reusable buffers, keeping memory consumption constant regardless of file size.
- **Memory-mapped files**: For large files, using `memmap2` to map files into memory, allowing for efficient access and manipulation.
- **State-machine architecture**: Efficient byte-to-byte processing without redundant stream buffering.
