use rust_i18n::{locale, set_locale};
use sys_locale::{get_locale};
use pngtotxt::{Args, open_infile, open_outfile, read_image, image_to_text};

/// Main routine
fn main() -> Result<(), Box<dyn std::error::Error>> {

    set_locale(& get_locale().unwrap_or(locale().to_string()));

    let args = Args::parse();

    let mut infile = open_infile(& args.ifn)?;

    let image = read_image(& mut infile, & args.format)?;
    let lines = image_to_text(image, & args.width, & args.threshold, & args.debug);

    // open output file not before conversion has succeeded to keep existing content on errors
    let mut outfile = open_outfile(& args.ofn, & args.append)?;
    for line in lines {
        outfile.write_all(line.as_bytes())?;
        outfile.write_all(b"\n")?;
    }
    Ok(())

}
