#[path = "../tests/fixtures/mod.rs"]
mod fixtures;

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "specify a destination .replay file",
        )
    })?;
    let mut output = std::fs::File::create_new(path)?;
    std::io::Write::write_all(
        &mut output,
        &fixtures::sample(fixtures::Options {
            encrypted_compressed: true,
            ..Default::default()
        }),
    )
}
