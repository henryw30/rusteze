mod color;
mod vec3;

use color::{Color, write_color};
use std::io::{self, BufWriter, Write};

fn main() -> io::Result<()> {
    // Image
    let image_width = 256;
    let image_height = 256;

    // Render
    let mut out = BufWriter::new(io::stdout().lock());
    writeln!(out, "P3\n{image_width} {image_height}\n255")?;

    for j in 0..image_height {
        eprint!("\rScanlines remaining: {} ", image_height - j);
        for i in 0..image_width {
            let pixel_color = Color::new(
                f64::from(i) / f64::from(image_width - 1),
                f64::from(j) / f64::from(image_height - 1),
                0.0,
            );
            write_color(&mut out, pixel_color)?;
        }
    }
    out.flush()?;
    eprintln!("\rDone.                 ");

    Ok(())
}
