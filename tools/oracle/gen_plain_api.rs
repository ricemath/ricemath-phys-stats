//! Regenerate with `bash tools/oracle/gen_plain_api.sh` from the repository root.

#[path = "../../tests/plain_api_unchanged.rs"]
mod pins;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    use std::io::Write;
    std::io::stdout().lock().write_all(pins::snapshot()?.as_bytes())?;
    Ok(())
}
