
use std::{env, io, fs, process};
use std::io::{Cursor, Write};

use image::{ImageFormat, ImageReader, GrayImage, Luma};

const UTF8_BLOCK_ELEMENTS : [&[u8]; 4] = [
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
    eprintln!("\
Usage: pngtotxt [OPTIONS] [CONTENT_TYPE] INPUT_FILENAME
This program converts an image to text using block graphic symbols.

Options:
  -a, --append                  Append text to output file
  -h, --help                    Display detailed help information
  -o, --output=OUTPUT_FILENAME  Output file name (default is standard output)
  -v, --version                 Display version information

CONTENT_TYPE     is the required content-type or MIME type of the input file.
                 If omitted the content-type is guessed.    
INPUT_FILENAME   is the name of the input file (required). Use '-' or 'stdin'
                 to read from standard input.
OUTPUT_FILENAME  is the name of the output file. Use '-', 'stdout', or 
                 omit the option to write to standard output.
                 
Hint:
Use option '--opticaltan=pngtotxt' for program aqbanking-cli to decode photo TANs
to console output
");
    process::exit(0);
}

fn version() {
    let name    = env!("CARGO_PKG_NAME");
    let version = env!("CARGO_PKG_VERSION");
    eprintln!("{name} {version}");
    process::exit(0);
}

fn gcd(a: usize, b: usize) -> usize {
    let mut am = a;
    if am != b {
        if am < b {
            am = gcd(b, am)
        } else {
            let mut bm = b;
            while bm != 0 {
                let t = bm;
                bm = am % t;
                am = t;
            }            
        }
    }
    am
}

fn get_horizontal_scale(pixels : &Vec<u8>, width : usize, height : usize) -> usize {
    let mut scale  = 0usize; 
    let mut jstart = 0usize;
    for i in 0..height {
        let mut p = pixels[i * width];
        for j in 1..width {
            let q = pixels[i * width + j];
            if p != q {
                if jstart == 0 {
                    jstart = j;
                } else {
                    if j > jstart {
                        scale = gcd(j - jstart, scale);
                    } else if j < jstart {
                        scale  = gcd(jstart - j, scale);
                        jstart = j;
                    }
                    if scale == 1 {
                        return scale;
                    }                       
                }
                p = q;
            }
        }
    }
    return scale;
}

fn get_vertical_scale(pixels : &Vec<u8>, width : usize, height : usize) -> usize {
    let mut scale  = 0usize; 
    let mut istart = 0usize;
    for j in 0..width {
        let mut p = pixels[j];
        for i in 1..height {
            let q = pixels[i * width + j];
            if p != q {
                if istart == 0 {
                    istart = i;
                } else {
                    if i > istart {
                        scale = gcd(i - istart, scale);
                    } else if i < istart {
                        scale  = gcd(istart - i, scale);
                        istart = i;
                    }
                    if scale == 1 {
                        return scale;
                    }                       
                }
                p = q;
            }
        }
    }
    return scale;
}
    
fn pixel_to_bool(p: &Luma<u8>) -> u8 {
    if p[0] > 128 { 0 } else { 1 }
}

struct Args {    
    ifn    : String,
    ofn    : String,
    append : bool,
    format : Option<ImageFormat>
}

impl Args {
    fn parse() -> Args {
        let mut append               = false;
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
                Some(s) if MIME_TYPES.contains(&s.as_str()) => format = ImageFormat::from_extension(&s[6..]),
                Some(s) if s == "-o" || s == "--output"  => { let arg = args.next();
                                                              if arg.is_none() { break; }
                                                              ofn = Some(arg.unwrap().clone()); },
                Some(s) if s.starts_with("--output=") &&
                           s.len() > 9                   => ofn = Some(s[9..].to_string()),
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
            format : format
        }
    }
}

/// Open image file for input either from standard input or from file
fn open_infile(ifn : &str) -> Result<Box<dyn io::Read>, Box<dyn std::error::Error>> {
    if ifn == "-" || ifn == "--stdin" {
        Ok(Box::new(io::stdin()))
    } else {
        Ok(Box::new(fs::OpenOptions::new()
           .read(true)
           .open(ifn)?))
    }
}
   
/// Open text file for output either to standard output or to file optinional in append mode  
fn open_outfile(ofn : &str, append : &bool) -> Result<Box<dyn io::Write>, Box<dyn std::error::Error>> {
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

fn read_image(infile : & mut dyn io::Read, format : & Option<ImageFormat>) -> Result<GrayImage, Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    infile.read_to_end(&mut bytes)?;
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().expect("Cursor io never fails");
    if format.is_some() {
        reader.set_format(format.unwrap());
    }
    Ok(reader
        .decode()
        .expect("decode io never fails")
        .into_luma8())                        
}

/// Convert gray image to text mapping pixels to block graphics
fn image_to_text(image : & GrayImage) -> Result<String, Box<dyn std::error::Error>> {
    
    let (width, height) = image.dimensions();
        let (width, height) : (usize, usize) = (usize::try_from(width)?, usize::try_from(height)?);
    
    let pixels: Vec<_> = image
        .pixels()
        .map(|p| pixel_to_bool(p)) // Thresholding
        .collect::<Vec<u8>>();

    let hscale = get_horizontal_scale(&pixels, width, height);
    let vscale = get_vertical_scale(&pixels, width, height);
       
    let block_elements : Vec<_> = UTF8_BLOCK_ELEMENTS.iter().map(|b| str::from_utf8(*b).unwrap()).collect();       
    let mut text : String = String::new();
    for i in (0..height).step_by(2 * vscale) {        
        for j in (0..width).step_by(hscale) {
            let k = pixels[i * width + j] + {if i + vscale < height {2 * pixels[(i + vscale) * width + j]} else {0}};
            text.push_str(block_elements[usize::from(k)]);        
        }        
        text.push_str("\n");    
    }
    Ok(text)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let args = Args::parse();
    
    let mut infile  = open_infile(&args.ifn)?;
    let mut outfile = open_outfile(&args.ofn, &args.append)?;
    
    let image = read_image(& mut infile, &args.format)?;                  
    let text  = image_to_text(&image)?;
    
    outfile.write(&text.as_bytes())?;    
    
    Ok(())

}

#[cfg(test)]
mod tests {
        
    #[test]
    fn gcd() {
        assert_eq!(super::gcd(0, 0), 0);
        
        assert_eq!(super::gcd(0, 1), 1);
        assert_eq!(super::gcd(0, 15), 15);
        
        assert_eq!(super::gcd(1, 0), 1);
        assert_eq!(super::gcd(15, 0), 15);

        assert_eq!(super::gcd(1, 1), 1);
        assert_eq!(super::gcd(15, 15), 15);
        
        assert_eq!(super::gcd(1, 3), 1);
        assert_eq!(super::gcd(3, 1), 1);
        
        assert_eq!(super::gcd(15, 6), 3);
        assert_eq!(super::gcd(6, 15), 3);        
    }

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
                  0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0,
                  0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0,
                  0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
                  
    const SCALE_2_1 : [u8; 108] = [
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                  0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 0, 0,
                  0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0,
                  0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0,
                  0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0,
                  0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0,
                  0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0,
                  0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0,
                  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];                  
                  
    #[test]
    fn get_horizontal_scale() {
        assert_eq!(super::get_horizontal_scale(&EMPTY.to_vec(), 12, 9), 0);
        assert_eq!(super::get_horizontal_scale(&SCALE_4_3.to_vec(), 12, 9), 4);
        assert_eq!(super::get_horizontal_scale(&SCALE_2_1.to_vec(), 12, 9), 2);
    }
    
    #[test]
    fn get_vertical_scale() {
        assert_eq!(super::get_vertical_scale(&EMPTY.to_vec(), 12, 9), 0);
        assert_eq!(super::get_vertical_scale(&SCALE_4_3.to_vec(), 12, 9), 3);
        assert_eq!(super::get_vertical_scale(&SCALE_2_1.to_vec(), 12, 9), 1);
    }
    
    #[test]
    fn image_to_text() {
        let mut infile = super::open_infile("qrcode.png").unwrap();
        let image = super::read_image(& mut infile, &Some(image::ImageFormat::Png)).unwrap();
        let text = super::image_to_text(&image).unwrap();
        let mut text_ref = String::new();
        super::open_infile("qrcode.txt").unwrap().read_to_string(& mut text_ref).unwrap();        
        assert_eq!(text, text_ref);
    }

}
   
