use gcd::Gcd as gcd;
use rqrr::{BitGrid, PreparedImage};
use std::{env, io, fs, process};
use std::io::{Cursor};
use std::sync::LazyLock;
use image::{ImageFormat, ImageReader, GenericImageView, DynamicImage, Pixel, RgbaImage, imageops};
use rust_i18n::{i18n, t};
use clap::{Arg, ArgAction, Command, value_parser};
use clap::builder::{NonEmptyStringValueParser, PossibleValuesParser};
use clap::error::{ContextKind, ContextValue, ErrorKind};

i18n!();

const MAX_TEXT_WIDTH   : u32   = 125; // version 25
const QUIET_AREA_WIDTH : usize = 4;
const WHITE_THRESHOLD  : u8    = 128;

/// Exit code for invalid command line arguments
const EXIT_USAGE : i32 = 2;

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
    UTF8_BLOCK_ELEMENTS.iter().map(|b| str::from_utf8(b).expect(& t!("Symbol %{symbol} not supported", symbol = format!("{b:?}")))).collect()
}

/// Block graphic symbols in current code page
static BLOCK_ELEMENTS : LazyLock<Vec<& str>> = LazyLock::new(set_block_elements);

/// Get help information
fn usage() -> String {
    format!("\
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
        option = "\x1b[96;1m--opticaltan=\x1b[0;36mpngtotxt\x1b[0m", binary = "\x1b[96;1maqbanking-cli\x1b[0m"))
}

/// Locale from the environment variables LANGUAGE, LC_ALL, LC_MESSAGES, or LANG (in this order),
/// otherwise the locale of the operating system.
/// The environment variables are checked on all platforms, i.e. also on Windows
pub fn user_locale() -> Option<String> {
    locale_from_env(|name| env::var(name).ok()).or_else(sys_locale::get_locale)
}

/// Locale from environment variables in BCP 47 format, e.g. "de_DE.UTF-8" is returned as "de-DE"
fn locale_from_env(var : impl Fn(&str) -> Option<String>) -> Option<String> {
    ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].iter()
        .filter_map(|name| var(name))
        // LANGUAGE may contain a list of locales
        .flat_map(|value| value.split(':').map(str::to_string).collect::<Vec<_>>())
        .map(|value| value.split(['.', '@']).next().unwrap_or_default().replace('_', "-"))
        .find(|locale| !locale.is_empty())
        // the POSIX locale means untranslated messages
        .map(|locale| if locale == "C" || locale == "POSIX" {"en".to_string()} else {locale})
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

    /// Parse command line arguments, exit with code 2 if they are invalid
    pub fn parse() -> Args {
        Args::parse_from(env::args().skip(1)).unwrap_or_else(|message| {
            eprintln!("{}\n{message}", usage());
            process::exit(EXIT_USAGE);
        })
    }

    /// Command line interface, help and version are printed by clap
    fn command() -> Command {
        let value = |name : &'static str| Arg::new(name).value_name(t!(name).to_string()).action(ArgAction::Set);
        let flag  = |name : &'static str, short : char| Arg::new(name).short(short).long(name);
        Command::new(env!("CARGO_PKG_NAME"))
            .version(env!("CARGO_PKG_VERSION"))
            .override_help(usage())
            .disable_help_flag(true)
            .disable_version_flag(true)
            // the first positional argument CONTENT_TYPE is optional
            .allow_missing_positional(true)
            // last occurrence of an option wins
            .args_override_self(true)
            .arg(flag("append",  'a').action(ArgAction::SetTrue))
            .arg(flag("debug",   'd').action(ArgAction::SetTrue))
            .arg(flag("help",    'h').action(ArgAction::Help))
            .arg(flag("version", 'v').action(ArgAction::Version))
            .arg(value("OUTPUT_FILE").short('o').long("output")
                     .value_parser(NonEmptyStringValueParser::new()))
            .arg(value("THRESHOLD").short('t').long("threshold")
                     .value_parser(value_parser!(u8)))
            .arg(value("WIDTH").short('w').long("width")
                     .value_parser(value_parser!(u32).range(1 ..)))
            .arg(value("CONTENT_TYPE").index(1)
                     .value_parser(PossibleValuesParser::new(MIME_TYPES)))
            .arg(value("INPUT_FILE").index(2).required(true)
                     .value_parser(NonEmptyStringValueParser::new()))
    }

    /// Parse the given arguments (without program name), returns an error message if they are invalid
    fn parse_from(args : impl Iterator<Item = String>) -> Result<Args, String> {
        let matches = Args::command()
                          .try_get_matches_from(std::iter::once(env!("CARGO_PKG_NAME").to_string()).chain(args))
                          .map_err(|error| match error.kind() {
                              ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => error.exit(),
                              _                                                  => error_message(&error)
                          })?;
        Ok(Args{
            ifn       : matches.get_one::<String>("INPUT_FILE").unwrap().clone(),
            ofn       : matches.get_one::<String>("OUTPUT_FILE").cloned().unwrap_or_else(|| "-".to_string()),
            append    : matches.get_flag("append"),
            debug     : matches.get_flag("debug"),
            width     : *matches.get_one("WIDTH").unwrap_or(&MAX_TEXT_WIDTH),
            threshold : *matches.get_one("THRESHOLD").unwrap_or(&WHITE_THRESHOLD),
            format    : matches.get_one::<String>("CONTENT_TYPE").and_then(|s| ImageFormat::from_extension(&s[6 .. ]))
        })
    }
}

/// Translated error message for an invalid command line, falls back to the message of clap
fn error_message(error : &clap::Error) -> String {
    let context = |kind| match error.get(kind) {
        Some(ContextValue::String(s)) => s.clone(),
        _                             => String::new()
    };
    // name of the argument without value name, e.g. "--output" instead of "--output <OUTPUT_FILE>"
    let argument = context(ContextKind::InvalidArg).split(' ').next().unwrap_or_default().to_string();
    let value    = context(ContextKind::InvalidValue);
    match error.kind() {
        ErrorKind::MissingRequiredArgument                     => t!("Missing input file"),
        ErrorKind::UnknownArgument if argument.starts_with('-') &&
                                      argument != "-"          => t!("Unknown option '%{option}'", option = argument),
        ErrorKind::UnknownArgument                             => t!("Unexpected argument '%{argument}'", argument = argument),
        ErrorKind::InvalidValue if value.is_empty()            => t!("Missing value for option '%{option}'", option = argument),
        ErrorKind::InvalidValue | ErrorKind::ValueValidation   => match argument.as_str() {
            "--threshold"                                      => t!("Not a valid threshold"),
            "--width"                                          => t!("Not a valid width"),
            a if *a == format!("[{}]", t!("CONTENT_TYPE"))     => t!("Not a supported content type '%{value}'", value = value),
            _                                                  => error.kind().to_string().into()
        },
        _                                                      => error.render().to_string().trim_end().to_string().into()
    }.to_string()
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
        Range{start, end, step}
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
        range.start %= range.step;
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
        range.start %= range.step;
        range.end   = ((image.height() - range.start - 1) / range.step + 1) * range.step + range.start;
    } else  {
        range.start = 0;
        range.end   = image.height();
        range.step  = 1;
    }
    range
}

/// Adjust horizontal and vertical ranges
fn adjust_ranges(yrange : & mut Range, xrange: & mut Range, max_text_width : & u32) {
    // use common step size in both directions
    xrange.step = yrange.step.gcd(xrange.step);
    // the common step size may be smaller, so do not skip complete steps at the beginning
    xrange.start %= xrange.step;
    yrange.start %= xrange.step;
    let max_text_width = (*max_text_width).max(1);
    let text_width     = xrange.size() / xrange.step;
    if text_width > max_text_width {
        // keep a multiple of the detected step size
        xrange.step *= text_width.div_ceil(max_text_width);
    }
    yrange.step = xrange.step;
    for range in [xrange, yrange] {
        // ignore incomplete steps at the end, unless nothing else would be left
        if range.size() >= range.step {
            range.end = range.start + (range.size() / range.step) * range.step;
        }
    }
}

/// Read image either from standard input or from file
pub fn open_infile(ifn : &str) -> Result<Box<dyn io::Read>, Box<dyn std::error::Error>> {
    if ifn == "-" || ifn == "stdin" {
        Ok(Box::new(io::stdin()))
    } else {
        Ok(Box::new(fs::OpenOptions::new()
           .read(true)
           .open(ifn)?))
    }
}

/// Write text either to standard output or to a file that can optionally be opened in append mode
/// Without append mode the content of an existing file is replaced
pub fn open_outfile(ofn : &str, append : &bool) -> Result<Box<dyn io::Write>, Box<dyn std::error::Error>> {
    if ofn == "-" || ofn == "stdout" {
        Ok(Box::new(io::stdout()))
    } else {
        Ok(Box::new(fs::OpenOptions::new()
           .write(true)
           .append(*append)
           .truncate(!*append)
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
        if !grids.is_empty() {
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
                push_quiet_lines(& mut lines, symbol(0), size);
                for y in (0 .. size).step_by(2) {
                    let dy_range = if y + 1 < size {0 .. 2} else {0 .. 1};
                    let mut line = String::new();
                    line.push_str(&symbol(0).repeat(4));
                    for x in 0 .. size {
                        let ib = dy_range.clone().into_iter().fold(0, |sum, dy| sum + if grid.bit(y + dy, x) {dy + 1} else {0});
                        line.push_str(symbol(ib));
                    }
                    line.push_str(&symbol(0).repeat(QUIET_AREA_WIDTH));
                    lines.push(line);
                }
                push_quiet_lines(& mut lines, symbol(0), size);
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

    let has_alpha = image.color().has_alpha();
    let mut img = image;
    // Reduce each step to a single pixel, borders that can be ignored are cropped
    if xrange.step > 1 {
        // number of steps, without those that are completely outside of the image
        let steps = |range : &Range, size : u32|
                        (range.size() / range.step).min((size - range.start).div_ceil(range.step)).max(1);
        let new_width  = steps(&xrange, width);
        let new_height = steps(&yrange, height);
        if *debug {
            eprintln!("Resizing image from {0}x{1} to {2}x{3}, offset {4}+{5}, step size {6}",
                      width, height, new_width, new_height, xrange.start, yrange.start, xrange.step);
        }
        // Take the pixel in the middle of each step. The last step may be incomplete, use last pixel in this case.
        let sample = |range : &Range, i : u32, size : u32|
                         (range.start + i * range.step + range.step.min(range.size()) / 2).min(size - 1);
        img = DynamicImage::ImageRgba8(RgbaImage::from_fn(new_width, new_height, |x, y|
                  img.get_pixel(sample(&xrange, x, width), sample(&yrange, y, height))));
        width  = new_width;
        height = new_height;
    }

    if has_alpha {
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
        image_to_text_by_pixel(& img, is_background)
    } else {
        image_to_text_by_pixel(
                   & img,
                   |x, y| img.get_pixel(x, y).to_luma()[0] < *threshold
               )
    }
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
            eprintln!("{}", line);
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

    fn parse(args : &[&str]) -> Result<Args, String> {
        Args::parse_from(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn test_parse_threshold_and_width() {
        for args in [["-t", "100", "-w", "80"].as_slice(),
                     ["--threshold", "100", "--width", "80"].as_slice(),
                     ["--threshold=100", "--width=80"].as_slice()] {
            let args = parse(&[args, ["in.png"].as_slice()].concat()).unwrap();
            assert_eq!((args.threshold, args.width, args.ifn.as_str()), (100, 80, "in.png"));
        }
    }

    #[test]
    fn test_parse_output() {
        assert_eq!(parse(&["in.png"]).unwrap().ofn, "-");
        for args in [["-o", "a=b", "in.png"].as_slice(),
                     ["--output", "a=b", "in.png"].as_slice(),
                     ["--output=a=b", "in.png"].as_slice()] {
            assert_eq!(parse(args).unwrap().ofn, "a=b");
        }
    }

    #[test]
    fn test_parse_invalid_arguments() {
        for args in [[].as_slice(),
                     ["in.png", "other.png"].as_slice(),
                     ["--unknown", "in.png"].as_slice(),
                     ["in.png", "-o"].as_slice(),
                     ["in.png", "--output="].as_slice(),
                     ["-t", "256", "in.png"].as_slice(),
                     ["-t", "x", "in.png"].as_slice(),
                     ["-w", "0", "in.png"].as_slice(),
                     ["-w", "-1", "in.png"].as_slice()] {
            assert!(parse(args).is_err(), "Arguments {args:?} should be rejected");
        }
    }

    /// Image with a deterministic, irregular pattern of blocks with given size
    fn pattern_image(width : u32, height : u32, block : u32, alpha : bool) -> DynamicImage {
        let image = DynamicImage::ImageLuma8(GrayImage::from_fn(width, height, |x, y| {
            let (x, y) = (x / block, y / block);
            image::Luma([if (x * 7 + y * 13 + x * y) % 5 < 2 {WHITE} else {BLACK}])
        }));
        if alpha {DynamicImage::ImageLumaA8(image.to_luma_alpha8())} else {image}
    }

    #[test]
    fn test_max_text_width() {
        // (width, height, block size, max. text width) -> text width
        for (width, height, block, max_width, expected) in [(1000, 1000, 2, 125, 125),
                                                            (1000, 1000, 2, 500, 500),
                                                            ( 600,  300, 3, 150, 100),
                                                            (1000,  100, 1, 125, 125),
                                                            (  20,   20, 1,   0,   1)] {
            let lines = image_to_text(pattern_image(width, height, block, false), &max_width, &WHITE_THRESHOLD, &false);
            assert!(lines.iter().all(|l| l.chars().count() == expected),
                    "Image {width}x{height} with block size {block}: {} instead of {expected}", lines[0].chars().count());
        }
    }

    /// Magnified images have to result in the same text as the original,
    /// even if blocks at the borders are incomplete
    #[test]
    fn test_shifted_blocks() {
        let to_text = |image| image_to_text(image, &MAX_TEXT_WIDTH, &WHITE_THRESHOLD, &false);
        // (block width, block height, horizontal offset, vertical offset, remaining pixels of last column and row)
        for (bw, bh, dx, dy, rest) in [(4, 4, 0, 0, 4), (4, 4, 1, 0, 4), (4, 4, 0, 3, 4), (4, 4, 3, 2, 4),
                                       (4, 4, 0, 0, 1), (4, 4, 1, 3, 1), (5, 5, 2, 4, 2), (4, 2, 3, 1, 1)] {
            let step   = if bw == bh {1} else {2}; // blocks are twice as wide as high
            let (columns, rows) = (12u32, 10u32);
            let color  = |x : u32, y : u32| if (x * 7 + y * 13 + x * y) % 5 < 2 {WHITE} else {BLACK};
            let width  = dx + (columns - 1) * bw + rest;
            let height = dy + (rows - 1) * bh + rest.min(bh);
            for alpha in [false, true] {
                // incomplete blocks at the left and upper border have the same color as their neighbours
                let image = DynamicImage::ImageLuma8(GrayImage::from_fn(width, height, |x, y|
                    image::Luma([color(x.saturating_sub(dx) / bw, y.saturating_sub(dy) / bh)])));
                let image = if alpha {DynamicImage::ImageLumaA8(image.to_luma_alpha8())} else {image};
                let shown_columns = (width - dx % (bw / step)).div_ceil(bw / step);
                let skipped       = dx / (bw / step);
                let expected = DynamicImage::ImageLuma8(GrayImage::from_fn(shown_columns, rows, |x, y|
                    image::Luma([color(x.saturating_sub(skipped) / step, y)])));
                assert_eq!(to_text(image), image_to_text_by_pixel(&expected, |x, y| expected.get_pixel(x, y)[0] < WHITE_THRESHOLD),
                           "Blocks {bw}x{bh}, offset {dx}+{dy}, rest {rest}, alpha {alpha}");
            }
        }
    }

    #[test]
    fn test_locale_from_env() {
        let locale = |vars : &[(&str, &str)]| locale_from_env(|name|
                         vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string()));
        assert_eq!(locale(&[]), None);
        assert_eq!(locale(&[("LANG", "de_DE.UTF-8")]), Some("de-DE".to_string()));
        assert_eq!(locale(&[("LANG", "de_DE.UTF-8"), ("LC_ALL", "uk_UA@euro")]), Some("uk-UA".to_string()));
        assert_eq!(locale(&[("LANG", "de_DE.UTF-8"), ("LANGUAGE", "en_GB:de")]), Some("en-GB".to_string()));
        assert_eq!(locale(&[("LANG", "de_DE.UTF-8"), ("LC_ALL", "C.UTF-8")]), Some("en".to_string()));
        assert_eq!(locale(&[("LANG", "de_DE.UTF-8"), ("LC_ALL", "POSIX"), ("LANGUAGE", "")]), Some("en".to_string()));
    }

    #[test]
    fn test_flat_image() {
        // image is less high than a single step
        for alpha in [false, true] {
            let lines = image_to_text(pattern_image(1000, 3, 1, alpha), &MAX_TEXT_WIDTH, &WHITE_THRESHOLD, &false);
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].chars().count(), 125);
            assert!(lines[0].contains(BLOCK_ELEMENTS[0]) && lines[0].contains(BLOCK_ELEMENTS[1]), "Content is lost");
        }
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
            let mut infile   = open_infile(infile_name).unwrap_or_else(|_| panic!("File '{}' does not exist", infile_name));
            let mut reffile  = open_infile(reffile_name).unwrap_or_else(|_| panic!("Reference file '{}' does not exist", reffile_name));
            let lines_ref    = read_text(& mut reffile);
            //let mut text_ref = String::new();
            //reffile.read_to_string(& mut text_ref).expect(& format!("Read to string from {} failed", reffile_name));
            let image     = read_image(& mut infile, &None).unwrap();
            let lines     = image_to_text(image, & MAX_TEXT_WIDTH, & WHITE_THRESHOLD, &false);


            assert_eq!(lines, lines_ref, "Assertion for file '{}' has failed", infile_name);
        }
    }
}
