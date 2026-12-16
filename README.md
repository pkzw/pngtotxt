# pngtotxt

Console program to convert an image (e.g. containing a QR-Code) to text using block graphic symbols.

The primary goal to develop this program has been to support [Aqbanking](https://www.aquamaniac.de/rdm/) console tools like `aqhbci-tool4` and `aqbanking-cli` in displaying QR-Code-based photoTANs without the need of invoking a graphical UI.

## Table of Contents

- Overview

- Dependencies

- Invocation/running

- Internationalization

- Building & Installing

- Supported Platforms

- Getting the Source via Git

## Overview

pngtotxt is a tiny tool to convert an image to text-based block graphic.

Home Page: [https://github.com/pkzw/pngtotxt](https://github.com/pkzw/pngtotxt)

## Dependencies

To build the executable Rust compiler version 1.89 or higher is required. Version 2 of pngtotxt has been reimplemented in Rust. It depends on the following crates:

- clap = { version = "4.6.10", features = ["string"] }

- gcd = "2.3.0"

- image = "0.25"

- rqrr = "0.11.0"

- rust-i18n = "4"

- sys-locale = "0.3.2"

## Running

The following example will convert a QR-Code in file [qrcode.png](./tests/qrcode.png) to a text file [qrcode.txt](./tests/qrcode.txt):

```
$ pngtotxt qrcode.png > qrcode.txt
```

Performing a SEPA bank transfer with aqbanking-cli displaying photoTAN as console output:

```
$ aqbanking-cli --opticaltan=pngtotxt sepatransfer --iban=...
```

See program help for more information:

```
$ pngtotxt --help
This program converts an image to text using block graphic symbols.
If QR codes are detected within the image, the QR codes are printed as text instead.

Usage: pngtotxt [OPTIONS] [<CONTENT_TYPE>] <INPUT_FILE>

Options:
  -a, --append                     Append text to output file
  -d, --debug                      Run in debug mode with additional tracing output to stderr
  -h, --help                       Display detailed help information
  -o, --output <OUTPUT_FILE>       Output file path (default is standard output)
  -t, --threshold <THRESHOLD>      Threshold for white detection. (default is 128)
  -v, --version                    Display version information
  -w, --width <WIDTH>              Maximum width for output (default is 125)

<CONTENT_TYPE>   Required content-type or MIME type of the input file. If omitted the content-type is guessed from input.
<INPUT_FILE>     Path of the input file (required). Use '-' or 'stdin' to read from standard input.
<OUTPUT_FILE>    Path of the output file. Use '-', 'stdout', or omit the option to write to standard output.
<THRESHOLD>      Threshold value. It must be in range from 0 to 255
<WIDTH>          Maximum text width. Images that are wider than this will be resized to this value

Hint:
Use option '--opticaltan=pngtotxt' for program aqbanking-cli to decode photo TANs to console output.
```

## Internationalization

The program supports internationalization with rust-i18n. Currently, the program is translated to English, German, and Ukrainian language.

The language is taken from the first of the environment variables `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, and `LANG` that is set, on all platforms including Windows. If none of them is set, the language of the operating system is used. The locale `C` or `POSIX` selects English. Unsupported languages fall back to English, too.

Example to display the help in German:

```
$ LC_ALL=de_DE.UTF-8 pngtotxt --help
```

## Building & Installing

The follwing example shows how to build the program on a Debian-based system:

```
# Install prerequisites
sudo apt update
sudo apt install -t trixie-backports rust-all
# Clone project from GitHub
mkdir -p ~/git
cd ~/git
git clone https://github.com/pkzw/pngtotxt
cd ~/git/pngtotxt
# Build project
cargo build
# Run automatic tests
cargo test
# Install for own user
cargo install --path . --root ~
```

For building on Windows platform see [README.W32.md](./README.W32.md)

## Supported Platforms

pngtotxt has been tested to work with the following operating systems:

- GNU/Linux  -- x86

- Windows    -- x86

pngtotxt can probably be made to work on any platform for which the dependencies can be fulfilled and a Rust compiler is available, given sufficient expertise and effort.

## Getting Source with Git

You can browse the code at [https://github.com/pkzw/pngtotxt](https://github.com/pkzw/pngtotxt). Clone URIs are on that page, or if you have a Github account you can fork it there.

Thank you.

