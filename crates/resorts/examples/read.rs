//! Reads a downloaded snow report: `cargo run -p first-chair-resorts --example read -- <id> <file>`

use first_chair_resorts::RESORTS;
use std::{env, error::Error, fs, io::Write, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let (Some(id), Some(file)) = (args.next(), args.next()) else {
        return Err("usage: read <resort id> <file>".into());
    };
    let resort = RESORTS
        .iter()
        .find(|resort| resort.id == id)
        .ok_or("unknown resort")?;
    let page = fs::read_to_string(file)?;
    let started = Instant::now();
    let reading = (resort.read)(&page)?;
    let took = started.elapsed();
    writeln!(
        std::io::stdout(),
        "{} inches, reported at {} (read in {took:?})",
        reading.new_snow.get(),
        reading.reported_at,
    )?;
    Ok(())
}
