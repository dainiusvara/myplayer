//! Diagnostic: what the Match your phone button reads off a phone plugged in
//! with USB debugging allowed.
//!
//!   cargo run --example phone_probe

fn main() -> anyhow::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let started = std::time::Instant::now();
    let read = runtime.block_on(spotifast::phone::read_minutes());
    println!("{read:?} in {:.1} s", started.elapsed().as_secs_f32());
    Ok(())
}
