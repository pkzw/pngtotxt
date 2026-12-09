use gcd::Gcd as gcd;
use rqrr::{BitGrid, PreparedImage};
use std::{env, io, fs, process};
use std::io::{Cursor};
use image::{ImageFormat, ImageReader, GenericImageView, DynamicImage, Pixel, imageops};
use rust_i18n::{i18n, t};

i18n!();

pub const MAX_TEXT_WIDTH   : u32 = 125; // version 25
pub const QUIET_AREA_WIDTH : usize = 4;
pub const WHITE_THRESHOLD  : u8    = 128;

pub const UTF8_BLOCK_ELEMENTS : [&[u8]; 4] = [
    b"\xC2\xA0",
    b"\xE2\x96\x80",
    b"\xE2\x96\x84",
    b"\xE2\x96\x88"];

//supported MIME type
const MIME_TYPES : [&str; 10] = [
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/webp",
    "image/pnm",
    "image/bmp",
    "image/ico",
    "image/hdr",
    "image/farbfeld",
    "image/qoi"];

fn usage() {
    let usage = format!("\
{0}
{1}

\x1b[92;1m{2}:\x1b[96m pngtotxt \x1b[0;36m[{3}] [{4}] {5}\x1b[0m

\x1b[92;1m{8}:\x1b[0m
  \x1b[1;96m-a\x1b[0m, \x1b[1;96m--append\x1b[0m                  {9}
  \x1b[1;96m-h\x1b[0m, \x1b[1;96m--help\x1b[0m                    {10}
  \x1b[1;96m-o\x1b[0m, \x1b[1;96m--output \x1b[0;36m{6:16}\x1b[0m {11}
  \x1b[1;96m-v\x1b[0m, \x1b[1;96m--version\x1b[0m                 {12}
  \x1b[1;96m-w\x1b[0m, \x1b[1;96m--width \x1b[0;36m{7:17}\x1b[0m {13}

\x1b[36m{4:16}\x1b[0m {14}
\x1b[36m{5:16}\x1b[0m {15}
\x1b[36m{6:16}\x1b[0m {16}

\x1b[92;1m{17}:\x1b[0m
{18}
",
    t!("This program converts an image to text using block graphic symbols."),
    t!("If QR codes are detected within the image, the QR codes are printed as text instead."),
    t!("Usage"),
    t!("OPTIONS"),
    format!("<{0}>", t!("CONTENT_TYPE")),
    format!("<{0}>", t!("INPUT_FILE")),
    format!("<{0}>", t!("OUTPUT_FILE")),    
    format!("<{0}>", t!("WIDTH")),
    t!("Options"),
    t!("Append text to output file"),
    t!("Display detailed help information"),
    t!("Output file path (default is standard output)"),
    t!("Display version information"),
    t!("Maximum width for output (default is %{width})", width = MAX_TEXT_WIDTH),
    t!("Required content-type or MIME type of the input file. If omitted the content-type is guessed from input."),
    t!("Path of the input file (required). Use '%{dash}' or '%{stdin}' to read from standard input.",
       dash = "\x1b[96;1m-\x1b[0m", stdin = "\x1b[96;1mstdin\x1b[0m"),    
    t!("Path of the output file. Use '%{dash}', '%{stdout}', or omit the option to write to standard output.",
       dash = "\x1b[96;1m-\x1b[0m", stdout = "\x1b[96;1mstdout\x1b[0m"),
    t!("Hint"),
    t!("Use option '%{option}' for program %{binary} to decode photo TANs to console output.", 
        option = "\x1b[96;1m--opticaltan=\x1b[0;36mpngtotxt\x1b[0m", binary = "\x1b[96;1maqbanking-cli\x1b[0m"));
    eprintln!("{usage}");
    process::exit(0);
}

fn version() {
    let name    = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");
    eprintln!("{name} {version}");
    process::exit(0);
}

/// Supported command line arguments
pub struct Args {
    pub ifn    : String,
    pub ofn    : String,
    pub append : bool,
    pub width  : u32,
    pub format : Option<ImageFormat>
}

impl Args {
    pub fn parse() -> Args {
        let mut append               = false;
        let mut width                = MAX_TEXT_WIDTH;        
        let mut ifn : Option<String> = None;
        let mut ofn : Option<String> = None;
        let mut args = env::args().skip(1);
        let mut format : Option<ImageFormat> = None;
        loop {
            let arg = args.next();
            match arg.as_ref() {
                Some(s) if s == "-a" || s == "--append"  => append = true,
                Some(s) if s == "-h" || s == "--help"    => usage(),
                Some(s) if s == "-v" || s == "--version" => version(),
                Some(s) if MIME_TYPES.contains(&s.as_str()) => format = ImageFormat::from_extension(&s[6 .. ]),
                Some(s) if s == "-o" || s == "--output"  => { let arg = args.next();
                                                              if arg.is_none() { break; }
                                                              ofn = Some(arg.unwrap().clone()); },
                Some(s) if s.starts_with("--output=") &&
                           s.len() > 9                   => ofn = Some(s[9 .. ].to_string()),
                Some(s) if s == "-w" || s == "--width"   => { let arg = args.next();
                                                              if arg.is_none() { break; }
                                                              width = u32::from_str_radix(&arg.unwrap(), 10).expect(&t!("Not a valid number")); },
                Some(s) if s.starts_with("--width=") &&
                           s.len() > 8                   => width = u32::from_str_radix(&s[8 .. ], 10).expect(&t!("Not a valid number")),
                                                                              
                Some(s) if s == "-"                      => ifn = Some(s.clone()),
                Some(s) if s.starts_with("-")            => usage(),
                Some(s) if ifn.is_none()                 => ifn = Some(s.clone()),
                Some(_)                                  => usage(),
                None                                     => break
            }
        }
        if ifn.is_none() {
            usage();
        }
        Args{
            ifn    : ifn.unwrap(),
            ofn    : ofn.unwrap_or_else(|| "-".to_string()),
            append : append,
            width  : width,
            format : format
        }
    }
}

#[derive(Debug)]
#[derive(PartialEq)]
struct Range {
    start : u32,
    end   : u32,
    step  : u32
}

impl Range {
    fn new(start : u32, end : u32, step : u32) -> Range {
        Range{start : start, end : end, step : step}
    }
    fn size(&self) -> u32 {
        self.end - self.start
    }
}

/// Get horizontal range and step size
fn get_horizontal_range(image : & DynamicImage) -> Range {
    let mut range = Range::new(0, 0, 0);
    for y in 0 .. image.height() {
        let mut p = image.get_pixel(0, y);
        for x in 1 .. image.width() {
            let q = image.get_pixel(x, y);
            if p != q {
                if range.start == 0 {
                    range.start = x;
                } else {
                    if x > range.start {
                        range.step  = (x - range.start).gcd(range.step);
                    } else if x < range.start {
                        range.step  = (range.start - x).gcd(range.step);
                        range.start = x;
                    }
                }
                p = q;
            }
        }
    }
    if range.step == 0 {
        range.step = 1;
    }
    if range.step > 1 {
        range.start = range.start % range.step;
        range.end   = ((image.width() - range.start - 1) / range.step + 1) * range.step + range.start;
    } else {
        range.start = 0;
        range.end   = image.width();
        range.step  = 1;
    }    
    range
}

/// Get vertical range and step size
fn get_vertical_range(image : & DynamicImage) -> Range {
    let mut range = Range::new(0, 0, 0);
    for x in 0 .. image.width() {
        let mut p = image.get_pixel(x, 0);
        for y in 1 .. image.height() {
            let q = image.get_pixel(x, y);
            if p != q {
                if range.start == 0 {
                    range.start = y;
                } else {
                    if y > range.start {
                        range.step = (y - range.start).gcd(range.step);
                    } else if y < range.start {
                        range.step  = (range.start - y).gcd(range.step);
                        range.start = y;
                    }
                }
                p = q;
            }
        }
    }
    if range.step > 1 {
        range.start = range.start % range.step;
        range.end   = ((image.height() - range.start - 1) / range.step + 1) * range.step + range.start;
    } else  {
        range.start = 0;
        range.end   = image.height();
        range.step  = 1;
    }
    return range;
}

// adjust ranges
fn adjust_ranges(yrange : & mut Range, xrange: & mut Range, max_text_width : & u32) {
    // use common step size in both directions
    xrange.step = yrange.step.gcd(xrange.step);
    let delta : u32;
    if {delta = (xrange.end - xrange.start) / xrange.step; delta} > *max_text_width {
        xrange.step = (delta + max_text_width - 1) / max_text_width;
        yrange.step = xrange.step;
    }
    xrange.end  = ((xrange.end - xrange.start) / xrange.step) * xrange.step;
    yrange.step = xrange.step;
    yrange.end  = ((yrange.end - yrange.start) / yrange.step) * yrange.step;
}

/// Read image either from standard input or from file
pub fn open_infile(ifn : &str) -> Result<Box<dyn io::Read>, Box<dyn std::error::Error>> {
    if ifn == "-" || ifn == "--stdin" {
        Ok(Box::new(io::stdin()))
    } else {
        Ok(Box::new(fs::OpenOptions::new()
           .read(true)
           .open(ifn)?))
    }
}

/// Write text either to standard output or to a file that can optionally be opened in append mode
pub fn open_outfile(ofn : &str, append : &bool) -> Result<Box<dyn io::Write>, Box<dyn std::error::Error>> {
    if ofn == "-" || ofn == "stdout" {
        Ok(Box::new(io::stdout()))
    } else {
        Ok(Box::new(fs::OpenOptions::new()
           .write(true)
           .append(*append)
           .create(true)
           .open(ofn)?))
    }
}

/// Read image file and decode to luma8 format
pub fn read_image(infile : & mut dyn io::Read, format : & Option<ImageFormat>) -> Result<DynamicImage, Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    infile.read_to_end(&mut bytes)?;
    let mut reader = ImageReader::new(Cursor::new(bytes))
                         .with_guessed_format()
                         .expect(&t!("Input file does not have expected format"));
    if format.is_some() {
        reader.set_format(format.unwrap());
    }
    Ok(reader.decode()?) //.expect(&t!("Input file does not have expected format"))
}

/// Convert image to text 
/// Try to detect QR codes within the image first
/// If not crop and resize image to fit into given width
pub fn image_to_text(image : DynamicImage, max_text_width : & u32) -> String {
    let block_elements : Vec<_> = UTF8_BLOCK_ELEMENTS.iter().map(|b| str::from_utf8(*b).unwrap()).collect();
    let mut text = String::new();
    for inverted in [false, true] {
        let symbol = |k : usize| &block_elements[if inverted {3 - k} else {k}];
        let mut img = PreparedImage::prepare({
                        let mut im = image.to_luma8();
                        if inverted {imageops::invert(& mut im)};
                        im
                      });
        let grids = img.detect_grids();
        if grids.len() > 0 {
            //at least one grid found
            for grid in grids {
                let grid = grid.grid;
                let size = grid.size();
                for _ in 0 .. QUIET_AREA_WIDTH / 2 {
                    text.push_str(&symbol(0).repeat(size + 2 * QUIET_AREA_WIDTH));
                    text.push_str("\n");
                }
                for i in (0 .. size).step_by(2) {
                    text.push_str(&symbol(0).repeat(4));
                    for j in 0 .. size {
                        let k = usize::from(grid.bit(i, j)) +
                                if i + 1 < size {
                                    2 * usize::from(grid.bit(i + 1, j))
                                } else {
                                    0
                                };
                        text.push_str(&symbol(k));
                    }
                    text.push_str(&symbol(0).repeat(QUIET_AREA_WIDTH));
                    text.push_str("\n");
                }
                for _ in 0 .. QUIET_AREA_WIDTH / 2 {
                    text.push_str(&symbol(0).repeat(size + 2 * QUIET_AREA_WIDTH));
                    text.push_str("\n");
                }
            }
            return text;
        }
    }

    //no grid found
    let (mut width, mut height) = image.dimensions();
    let mut xrange = get_horizontal_range(&image);
    let mut yrange = get_vertical_range(&image);
    adjust_ranges(& mut yrange, & mut xrange, max_text_width);
        
    let mut img = image;
    // crop image if some borders can be ignored
    if yrange.size() < height || xrange.size() < width {
        width  = xrange.size();
        height = yrange.size();
        img = img.crop_imm(xrange.start, yrange.start, width, height);
    }
    // Resize image if width exceeds MAX_TEXT_WIDTH 
    if xrange.step > 1 || yrange.step > 1 {
        width  /= xrange.step;
        height /= yrange.step;
        img = img.resize(width, height, imageops::FilterType::Nearest);             
    }
    // convert remaining image into block graphics symbols 
    // by combining two vertically adjacent pixels into a single symbol
    for y in (0 .. height).step_by(2) {
        let dy_end = if y + 1 < height {2} else {1};
        for x in 0 .. width  {
            let ib = (0 .. dy_end).into_iter().fold(0, |sum, dy|             
                if img.get_pixel(x, y + dy).to_luma()[0] < WHITE_THRESHOLD {
                    sum + dy + 1
                } else {
                    sum
                });   
            text.push_str(block_elements[ib as usize]);
        }
        text.push_str("\n");
    }
    return text;
}


#[cfg(test)]
mod tests {

    use image::GrayImage;
    use std::path::Path;    
    use super::*;

    const EMPTY : [u8; 108] = [
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    const SCALE_4_3 : [u8; 108] = [
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0,
                  0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0,
                  0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    const SCALE_2_1 : [u8; 108] = [
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 0,
                  0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0,
                  0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0,
                  0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0,
                  0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0,
                  0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    fn vec_to_image(pixels : Vec<u8>, width : u32, height : u32) -> DynamicImage {
        DynamicImage::ImageLuma8(GrayImage::from_raw(width, height, pixels.to_vec()).expect("Failed"))
    }
    
    #[test]
    fn test_get_horizontal_range() {
        assert_eq!(get_horizontal_range(&vec_to_image(EMPTY.to_vec(),     12, 9)), Range::new(0, 12, 1));
        assert_eq!(get_horizontal_range(&vec_to_image(SCALE_4_3.to_vec(), 12, 9)), Range::new(0, 12, 4));
        assert_eq!(get_horizontal_range(&vec_to_image(SCALE_2_1.to_vec(), 12, 9)), Range::new(1, 13, 2));
    }

    #[test]
    fn test_get_vertical_range() {
        assert_eq!(get_vertical_range(&vec_to_image(EMPTY.to_vec(),     12, 9)), Range::new(0,  9, 1));
        assert_eq!(get_vertical_range(&vec_to_image(SCALE_4_3.to_vec(), 12, 9)), Range::new(1, 10, 3));
        assert_eq!(get_vertical_range(&vec_to_image(SCALE_2_1.to_vec(), 12, 9)), Range::new(0,  9, 1));
    }

    #[test]
    fn test_image_to_text() {
        for infile_name in ["qrcode.png", "qrcode.jpg", "qrcode.webp",
                            "qrcode1.png", "qrcode_inv.png", "qrcode_512x512.png"] {
            let outfile_path = Path::new(infile_name).with_extension("txt");
            let outfile_name = outfile_path.to_str().unwrap();
            let mut infile   = open_infile(&infile_name).unwrap();
            let image        = read_image(& mut infile, &None).unwrap();
            let text         = image_to_text(image, & MAX_TEXT_WIDTH);
            let mut text_ref = String::new();
            open_infile(&outfile_name).unwrap().read_to_string(& mut text_ref).unwrap();
            assert_eq!(text, text_ref, "Assertion for file '{}' has failed", infile_name);
        }
    }
}
