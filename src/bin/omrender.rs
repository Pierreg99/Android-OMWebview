use std::io::{self, Read};
use omwebview::{render, Profile, MAX_INPUT};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut source = String::new();
    io::stdin().take((MAX_INPUT + 1) as u64).read_to_string(&mut source)?;
    let display = render(&source, 360, Profile::Balanced)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{e:?}")))?;
    print!("{display}");
    Ok(())
}
