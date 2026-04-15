use rand::Rng;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::error::AnonymizeError;

pub fn append_trailing_bytes(path: &Path, min: usize, max: usize) -> Result<usize, AnonymizeError> {
    let mut rng = rand::thread_rng();
    let count = rng.gen_range(min..=max);

    let mut random_bytes = vec![0u8; count];
    rng.fill(&mut random_bytes[..]);

    let mut file = OpenOptions::new().append(true).open(path)?;
    file.write_all(&random_bytes)?;
    file.flush()?;

    Ok(count)
}
