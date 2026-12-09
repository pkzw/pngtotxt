use rust_i18n::{locale, set_locale};
use sys_locale::{get_locale};
use pngtotxt::{Args, open_infile, open_outfile, read_image, image_to_text};

// main routine
fn main() -> Result<(), Box<dyn std::error::Error>> {

    set_locale(&get_locale().unwrap_or(locale().to_string()));
    
    let args = Args::parse();

    let mut infile  = open_infile(&args.ifn)?;
    let mut outfile = open_outfile(&args.ofn, &args.append)?;

    let image = read_image(& mut infile, &args.format)?;
    let text  = image_to_text(image, &args.width);
    outfile.write(&text.as_bytes())?;

    Ok(())

}
