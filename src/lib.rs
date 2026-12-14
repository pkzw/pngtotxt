use gcd::Gcd as gcd;
use rqrr::{BitGrid, PreparedImage};
use std::{env, io, fs, process};
use std::io::{Cursor};
use std::sync::LazyLock;
use image::{ImageFormat, ImageReader, GenericImageView, DynamicImage, Pixel, imageops};
use rust_i18n::{i18n, t};

i18n!();

const MAX_TEXT_WIDTH   : u32   = 125; // version 25
const QUIET_AREA_WIDTH : usize = 4;
const WHITE_THRESHOLD  : u8    = 128;

const BLACK : u8 = 0;
const WHITE : u8 = 255;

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

/// Block graphic symbols in UTF-8
const UTF8_BLOCK_ELEMENTS : [&[u8]; 4] = [
    b"\xC2\xA0",
    b"\xE2\x96\x80",
    b"\xE2\x96\x84",
    b"\xE2\x96\x88"];

/// Convert UTF-8 block graphic symbols into current code page
fn set_block_elements() -> Vec<&'static str> {
    UTF8_BLOCK_ELEMENTS.iter().map(|b| str::from_utf8(*b).expect(& t!("Symbol %{symbol} not supported", symbol = format!("{b:?}")))).collect()
}

/// Block graphic symbols in current code page
static BLOCK_ELEMENTS : LazyLock<Vec<& str>> = LazyLock::new(set_block_elements);

/// Print help information
fn usage() {
    let usage = format!("\
{0}
{1}

\x1b[92;1m{2}:\x1b[96m pngtotxt \x1b[0;36m[{3}] [{4}] {5}\x1b[0m

\x1b[92;1m{9}:\x1b[0m
  \x1b[1;96m-a\x1b[0m, \x1b[1;96m--append\x1b[0m                     {10}
  \x1b[1;96m-d\x1b[0m, \x1b[1;96m--debug\x1b[0m                      {11}
  \x1b[1;96m-h\x1b[0m, \x1b[1;96m--help\x1b[0m                       {12}
  \x1b[1;96m-o\x1b[0m, \x1b[1;96m--output \x1b[0;36m{6:19}\x1b[0m {13}
  \x1b[1;96m-t\x1b[0m, \x1b[1;96m--threshold \x1b[0;36m{7:16}\x1b[0m {14}
  \x1b[1;96m-v\x1b[0m, \x1b[1;96m--version\x1b[0m                    {15}
  \x1b[1;96m-w\x1b[0m, \x1b[1;96m--width \x1b[0;36m{8:20}\x1b[0m {16}

\x1b[36m{4:16}\x1b[0m {17}
\x1b[36m{5:16}\x1b[0m {18}
\x1b[36m{6:16}\x1b[0m {19}
\x1b[36m{7:16}\x1b[0m {20}
\x1b[36m{8:16}\x1b[0m {21}

\x1b[92;1m{22}:\x1b[0m
{23}
",
    t!("This program converts an image to text using block graphic symbols."),
    t!("If QR codes are detected within the image, the QR codes are printed as text instead."),
    t!("Usage"),
    t!("OPTIONS"),
    format!("<{0}>", t!("CONTENT_TYPE")),
    format!("<{0}>", t!("INPUT_FILE")),
    format!("<{0}>", t!("OUTPUT_FILE")),
    format!("<{0}>", t!("THRESHOLD")),
    format!("<{0}>", t!("WIDTH")),
    t!("Options"),
    t!("Append text to output file"),
    t!("Run in debug mode with additional tracing output to %{stderr}", stderr = "\x1b[96;1mstderr\x1b[0m"),
    t!("Display detailed help information"),
    t!("Output file path (default is standard output)"),
    t!("Threshold for white detection. (default is %{threshold})", threshold = WHITE_THRESHOLD),
    t!("Display version information"),
    t!("Maximum width for output (default is %{width})", width = MAX_TEXT_WIDTH),
    t!("Required content-type or MIME type of the input file. If omitted the content-type is guessed from input."),
    t!("Path of the input file (required). Use '%{dash}' or '%{stdin}' to read from standard input.",
       dash = "\x1b[96;1m-\x1b[0m", stdin = "\x1b[96;1mstdin\x1b[0m"),
    t!("Path of the output file. Use '%{dash}', '%{stdout}', or omit the option to write to standard output.",
       dash = "\x1b[96;1m-\x1b[0m", stdout = "\x1b[96;1mstdout\x1b[0m"),
    t!("Threshold value. It must be in range from 0 to 255"),
    t!("Maximum text width. Images that are wider than this will be resized to this value"),
    t!("Hint"),
    t!("Use option '%{option}' for program %{binary} to decode photo TANs to console output.",
        option = "\x1b[96;1m--opticaltan=\x1b[0;36mpngtotxt\x1b[0m", binary = "\x1b[96;1maqbanking-cli\x1b[0m"));
    eprintln!("{usage}");
    process::exit(0);
}

/// Print version information
fn version() {
    let name    = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");
    eprintln!("{name} {version}");
    process::exit(0);
}

/// Supported command line arguments
pub struct Args {
    pub ifn       : String,
    pub ofn       : String,
    pub append    : bool,
    pub debug     : bool,
    pub width     : u32,
    pub threshold : u8,
    pub format    : Option<ImageFormat>
}

impl Args {

    /// Parse command line arguments
    pub fn parse() -> Args {
        let mut append               = false;
        let mut debug                = false;
        let mut width                = MAX_TEXT_WIDTH;
        let mut threshold            = WHITE_THRESHOLD;
        let mut ifn : Option<String> = None;
        let mut ofn : Option<String> = None;
        let mut args = env::args().skip(1);
        let mut format : Option<ImageFormat> = None;
        loop {
            let arg = args.next();
            match arg.as_ref() {
                Some(s) if s == "-a" || s == "--append"     => append = true,
                Some(s) if s == "-d" || s == "--debug"      => debug = true,
                Some(s) if s == "-h" || s == "--help"       => usage(),
                Some(s) if s == "-v" || s == "--version"    => version(),
                Some(s) if MIME_TYPES.contains(&s.as_str()) => format = ImageFormat::from_extension(&s[6 .. ]),
                Some(s) if s == "-o" || s == "--output"     => { let arg = args.next();
                                                              if arg.is_none() { break; }
                                                              ofn = Some(arg.unwrap().clone()); },
                Some(s) if s.starts_with("--output=") &&
                           s.len() > 9                      => ofn = Some(s[9 .. ].to_string()),
                Some(s) if s == "-t" || s == "--threshod"   => { let arg = args.next();
                                                                 if arg.is_none() { break; }
                                                                 threshold = u8::from_str_radix(&arg.unwrap(), 10).expect(&t!("Not a valid threshold")); },
                Some(s) if s.starts_with("--threshold=") &&
                           s.len() > 12                     => threshold = u8::from_str_radix(&s[12 .. ], 10).expect(&t!("Not a valid threshold")),
                Some(s) if s == "-w" || s == "--width"      => { let arg = args.next();
                                                                 if arg.is_none() { break; }
                                                                 width = u32::from_str_radix(&arg.unwrap(), 10).expect(&t!("Not a valid width")); },
                Some(s) if s.starts_with("--width=") &&
                           s.len() > 8                      => width = u32::from_str_radix(&s[8 .. ], 10).expect(&t!("Not a valid width")),
                Some(s) if s == "-"                         => ifn = Some(s.clone()),
                Some(s) if s.starts_with("-")               => usage(),
                Some(s) if ifn.is_none()                    => ifn = Some(s.clone()),
                Some(_)                                     => usage(),
                None                                        => break
            }
        }
        if ifn.is_none() {
            usage();
        }
        Args{
            ifn       : ifn.unwrap(),
            ofn       : ofn.unwrap_or_else(|| "-".to_string()),
            append    : append,
            debug     : debug,
            width     : width,
            threshold : threshold,
            format    : format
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

/// Adjust horizontal and vertical ranges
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

/// Append quiet (i.e. empty) lines surrounding an QR code to output
fn push_quiet_lines(lines : & mut Vec<String>, symbol : & str, size : usize) {
    for _ in 0 .. QUIET_AREA_WIDTH / 2 {
        let line = symbol.repeat(size + 2 * QUIET_AREA_WIDTH);
        lines.push(line);
    }
}

/// Convert image pixel by pixel to text, closure `is_background` tests for each pixel if it has background level
fn image_to_text_by_pixel<F>(image: & DynamicImage, is_background : F) -> Vec<String>
    where F: Fn(u32, u32) -> bool {
    let width     = image.width();
    let height    = image.height();

    // combine two vertically adjacent pixels into a single symbol
    let mut lines = Vec::new();
    for y in (0 .. height).step_by(2) {
        let dy_end = if y + 1 < height {2} else {1};
        let mut line = String::new();
        for x in 0 .. width  {
            let ib = (0 .. dy_end).into_iter().fold(0, |sum, dy| if is_background(x, y + dy) {sum + dy + 1} else {sum});
            line.push_str(BLOCK_ELEMENTS[ib as usize]);
        }
        lines.push(line);
    }
    lines
}

/// Convert image to text
/// Firstly, it tries to detect QR codes within the image
/// If no QR codes are found the image is cropped and resized to fit into the given (text) width
pub fn image_to_text(image : DynamicImage, max_text_width : & u32, threshold : & u8, debug : & bool) -> Vec<String> {
    for inverted in [false, true] {
        if *debug {
            if inverted {
                eprintln!("Tying to detect QR codes within inverted image...");
            } else {
                eprintln!("Tying to detect QR codes within original image...");
            }
        }
        let symbol = |k : usize| & BLOCK_ELEMENTS[if inverted {3 - k} else {k}];
        let mut img = PreparedImage::prepare({
                        let mut im = image.to_luma8();
                        if inverted {imageops::invert(& mut im)};
                        im
                      });
        let grids = img.detect_grids();
        if grids.len() > 0 {
            //at least one grid found
            if * debug {
                eprintln!("Found {0} QR code(s)", grids.len());
            }
            let mut lines : Vec<String> = Vec::new();
            for (i, grid) in grids.into_iter().enumerate() {
                let grid = grid.grid;
                let size = grid.size();
                if *debug {
                    eprintln!("Grid {0} has size {1}x{1}", i + 1, grid.size());
                }
                push_quiet_lines(& mut lines, & symbol(0), size);
                for y in (0 .. size).step_by(2) {
                    let dy_range = if y + 1 < size {0 .. 2} else {0 .. 1};
                    let mut line = String::new();
                    line.push_str(&symbol(0).repeat(4));
                    for x in 0 .. size {
                        let ib = dy_range.clone().into_iter().fold(0, |sum, dy| sum + if grid.bit(y + dy, x) {dy + 1} else {0});
                        line.push_str(&symbol(ib));
                    }
                    line.push_str(&symbol(0).repeat(QUIET_AREA_WIDTH));
                    lines.push(line);
                }
                push_quiet_lines(& mut lines, & symbol(0), size);
            }
            return lines;
        }
        if * debug {
            eprintln!("No QR codes found");
        }
    }

    // no grid found
    let (mut width, mut height) = image.dimensions();
    let mut xrange = get_horizontal_range(&image);
    let mut yrange = get_vertical_range(&image);
    adjust_ranges(& mut yrange, & mut xrange, max_text_width);

    let mut img = image;
    // crop image if some borders can be ignored
    if yrange.size() < height || xrange.size() < width {
        if *debug {
            eprintln!("Cropping image from {0}x{1} to {2}x{3}+{4}+{5}",
                      width, height, xrange.size(), yrange.size(),
                      xrange.start, yrange.start);
        }
        width  = xrange.size();
        height = yrange.size();
        img = img.crop_imm(xrange.start, yrange.start, width, height);
    }
    // Resize image if width exceeds MAX_TEXT_WIDTH
    if xrange.step > 1 || yrange.step > 1 {
        if *debug {
            eprintln!("Resizing image from {0}x{1} to {2}x{3}", width, height, width / xrange.step, height / yrange.step);
        }
        width  /= xrange.step;
        height /= yrange.step;
        img = img.resize(width, height, imageops::FilterType::Nearest);
    }

    let lines;
    if img.has_alpha() {
        // image has alpha channel
        let mean_level = ((0 .. height)
                            .into_iter()
                            .fold(0u32, |ysum, y| ysum +
                                (0 .. width)
                                    .into_iter()
                                    .fold(0u32, |xsum, x| {
                                        let pixel    = img.get_pixel(x, y).to_luma_alpha();
                                        let fg_level = pixel[0] as u32;
                                        let alpha    = pixel[1] as u32;
                                        xsum + (alpha * fg_level + (WHITE as u32 - alpha) * *threshold as u32) / WHITE as u32
                                    }
                                )
                            ) / (height * width)
                        ) as u8;
        let bg_level = if mean_level < *threshold {WHITE} else {BLACK} as u16;
        let is_background = |x, y| {
                           let t        = img.get_pixel(x, y).to_luma_alpha();
                           let fg_level = t[0] as u16;
                           let alpha    = t[1] as u16;
                           ((alpha * fg_level + (WHITE as u16 - alpha) * bg_level) / WHITE as u16) < *threshold as u16
                        };
        lines = image_to_text_by_pixel(& img, is_background);
    } else {
        lines = image_to_text_by_pixel(
                   & img,
                   |x, y| img.get_pixel(x, y).to_luma()[0] < *threshold
               );
    }
    return lines;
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
    use std::io::BufRead;

    fn read_text<T>(infile : T) -> Vec<String>
        where T : io::Read {
        let mut lines : Vec<String> = Vec::new();
        for line in io::BufReader::new(infile).lines() {
            let line = line.expect("Reason");
            eprintln!("{}", &line);
            lines.push(line.clone());
        }
        lines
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
        env::set_current_dir("tests").expect("Subdirectory 'tests' does not exist");
        for infile_name in ["qrcode.png", "qrcode.jpg", "qrcode.webp",
                            "qrcode1.png", "qrcode_inv.png", "qrcode_512x512.png",
                            "rust_logo_125x125.png", "rust_logo_250x250.png",
                            "rust_logo_256x256.png", "rust_logo_256x256_inv.png",
                            "rust_logo_32x32.png", "rust_logo_318x318.png"] {
            let reffile_path = Path::new(infile_name).with_extension("txt");
            let reffile_name = reffile_path.to_str().unwrap();
            let mut infile   = open_infile(& infile_name).expect(& format!("File '{}' does not exist", infile_name));
            let mut reffile  = open_infile(& reffile_name).expect(& format!("Reference file '{}' does not exist", reffile_name));
            let lines_ref    = read_text(& mut reffile);
            //let mut text_ref = String::new();
            //reffile.read_to_string(& mut text_ref).expect(& format!("Read to string from {} failed", reffile_name));
            let image     = read_image(& mut infile, &None).unwrap();
            let lines     = image_to_text(image, & MAX_TEXT_WIDTH, & WHITE_THRESHOLD, &false);


            assert_eq!(lines, lines_ref, "Assertion for file '{}' has failed", infile_name);
        }
    }
}
