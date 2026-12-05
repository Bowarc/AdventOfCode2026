pub fn read_buffered_with_hint(path: &str) -> std::io::Result<String> {
    use std::fs::File;
    use std::io::{BufReader, Read as _};
    let file = File::open(format!("inputs/{path}"))?;
    let metadata = file.metadata()?;
    let size = usize::try_from(metadata.len()).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "File is too large to fit in memory on this platform",
        )
    })?;

    let mut reader = BufReader::with_capacity(64 * 1024, file); // 64KB buffer
    let mut buffer = Vec::with_capacity(size); // Pre-allocate
    reader.read_to_end(&mut buffer)?;
    Ok(unsafe{String::from_utf8_unchecked(buffer)})
}
