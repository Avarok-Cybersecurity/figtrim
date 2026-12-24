//! The README's quick start; CI runs it.
use figtrim::{Error, Notation};

fn main() -> Result<(), Error> {
    let mut css = String::new();

    let n = figtrim::write(&mut css, 0.1 + 0.2)?; // f64: 15 significant digits
    assert_eq!(n, Notation { decimal_point: true, scientific: false });
    css.push_str("px ");

    figtrim::write(&mut css, 100.0f32 / 3.0)?; // f32: 6 significant digits
    css.push_str("% ");

    let n = figtrim::write(&mut css, 1.5e-9)?;
    assert!(n.scientific);

    assert_eq!(css, "0.3px 33.3333% 1.5e-9");
    assert!(matches!(figtrim::write(&mut css, f32::NAN), Err(Error::NonFinite)));
    println!("{css}");
    Ok(())
}
