//! Regenerate the checked-in ICO from the same pixels used for Settings.
//! Run from the project root with cargo run --offline --example generate_icon.
use garast::core::dib::{from_rows, Dib};
use garast::platform::{brand_icon, png, OleGuard};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ole = OleGuard::new()?;
    let sizes = [16, 24, 32, 48, 64, 128, 256];
    let mut directory = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut images = Vec::new();
    for size in sizes {
        let mut pixels = brand_icon::render(size);
        // PNG uses unassociated alpha.
        for p in pixels.chunks_exact_mut(4) {
            let a = p[3] as u32;
            for c in &mut p[..3] {
                *c = (*c as u32 * 255 + a / 2).checked_div(a).unwrap_or(0) as u8;
            }
        }
        let bytes = from_rows((size, size), true, &pixels).unwrap();
        let image = png::encode(&Dib::parse(&bytes).unwrap())?;
        let offset = 6 + sizes.len() * 16 + images.len();
        directory.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        directory.extend((image.len() as u32).to_le_bytes());
        directory.extend((offset as u32).to_le_bytes());
        images.extend(image);
    }
    directory.extend(images);
    std::fs::write("assets/garast.ico", directory)?;
    Ok(())
}
