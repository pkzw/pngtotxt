# pngtotxt
Console program to convert a PNG image (e.g. a QR-Code) to text using block graphic symbols.

The primary goal to develop this program has been to support [Aqbanking](https://www.aquamaniac.de/rdm/) console tools like `aqhbci-tool4` and `aqbanking-cli` in displaying QR-Code-based photoTANs without the need of invoking a graphical UI.

Table of Contents
-----------------

  - Overview
  - Dependencies
  - Invocation/running
  - Internationalization
  - Building & Installing
  - Supported Platforms
  - Getting the Source via Git


Overview
--------

pngtotxt is a tiny tool to convert a PNG image to text-based block graphic.

Home Page:
https://github.com/pkzw/pngtotxt


Dependencies
------------

To build the executable Rust compiler version 1.88 or higher is required.
Version 2 of pngtotxt has been reimplemented in Rust.
It depends on the following crates:
- gcd = "2.3.0"
- image = "0.25"
- rqrr = "0.11.0"
- rust-i18n = "4"
-. sys-locale = "0.3.2"

Running
-------

The following example will convert a QR-Code in file [qrcode.png](qrcode.png) to a text file [qrcode.txt](qrcode.txt):

```sh
$ pngtotxt qrcode.png > qrcode.txt
```
Performing a SEPA bank transfer with aqbanking-cli displaying photoTAN as console output:

```sh
$ aqbanking-cli --opticaltan=pngtotxt sepatransfer --iban=...
```

See program help for more information:

```sh
$ pngtotxt --help
This program converts an image to text using block graphic symbols.
If QR codes are detected within the image, the QR codes are printed as text instead.

Usage: pngtotxt [OPTIONS] [<CONTENT_TYPE>] <INPUT_FILE>

Options:
  -a, --append                  Append text to output file
  -h, --help                    Display detailed help information
  -o, --output <OUTPUT_FILE>    Output file path (default is standard output)
  -v, --version                 Display version information
  -w, --width <WIDTH>           Maximum width for output (default is 125)

<CONTENT_TYPE>   Required content-type or MIME type of the input file. If omitted the content-type is guessed from input.
<INPUT_FILE>     Path of the input file (required). Use '-' or 'stdin' to read from standard input.
<OUTPUT_FILE>    Path of the output file. Use '-', 'stdout', or omit the option to write to standard output.

Hint:
Use option '--opticaltan=pngtotxt' for program aqbanking-cli to decode photo TANs to console output.
```


Internationalization
--------------------

The program supports internationaliztion with rust-i18n.
Currently, the program is localized to English, German, and Ukrainian language. 

Building & Installing
---------------------

The follwing example shows how to build the program on a Debian-based system:

```sh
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
For building on Windows platform see [README.W32.md](README.W32.md)

Supported Platforms
-------------------

pngtotxt has been tested to work with the following operating systems:
- GNU/Linux  -- x86
- Windows    -- x86

pngtotxt can probably be made to work on any platform for which the dependencies
can be fulfilled and a Rust compiler is available, given sufficient expertise
and effort.


Getting Source with Git
-----------------------

You can browse the code at https://github.com/pkzw/pngtotxt. 
Clone URIs are on that page, or if you have a Github account
you can fork it there.

Thank you.
