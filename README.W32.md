# Build instructions for Windows

Building pngtotxt on Windows is possible using MSYS2 building platform.

## Prerequisites

### MSVC with Visual Studio

Install Visual Studio via the `WinGet` package manager (for details see [MSVC prerequisites](https://rust-lang.github.io/rustup/installation/windows-msvc.html#winget):

```
winget install --id Microsoft.VisualStudio.2022.Community --source winget --force --override "--add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.VC.Tools.ARM64 --add Microsoft.VisualStudio.Component.Windows11SDK.22621 --addProductLang En-us"
```

You can replace “Community” with “BuildTools” in the above command if you already have a Visual Studio license.

### Rust

Install Rust with WinGet:

```
winget install Rustlang.Rust.MSVC
```

## Build instructions

### Get sources from [Github](https://github.com/pkzw/pngtotxt)

Download current version, unzip, and change to project directory:

```
curl -L https://github.com/pkzw/pngtotxt/archive/refs/heads/master.zip -o pngtotxt.zip
tar -xvf pngtotxt.zip
cd .\pngtotxt-master
```

### Build project

```
cargo build
```

### Run automatic tests

```
cargo test
```

### Install

```
cargo install --path .
```

