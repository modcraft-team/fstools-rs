# fstools (ModCraft fork)

This is a fork of [soulsmods/fstools-rs](https://github.com/soulsmods/fstools-rs) by Gary Tierney and
Vincent Swarte, turned into a small command line tool that takes single files out of an installed
copy of Elden Ring. Windows builds are on the
[releases page](https://github.com/modcraft-team/fstools-rs/releases).

Changes from the original, all on the `modcraft` branch:

- `get` extracts files by their exact path. The original `extract` matches part of a name.
- The `DLC` and `sd_dlc02` archives are read when they are installed.
- A file that does not exist is an error with a non-zero exit code. `get` then writes nothing.
- Extracted files keep their folders, and writing into the game folder is refused.
- `--keys-path` (or `ER_KEYS_PATH`) sets the folder with the archive keys. The default is the `keys`
  folder next to the program.
- The Windows build is a single exe without runtime dependencies.

The `main` branch is the unchanged original.

```shell
fstools_cli --game-path "<...>/ELDEN RING/Game" --keys-path <keys> get /msg/engus/menu_dlc02.msgbnd.dcx -o <output>
```

`get` writes files as they are stored, so a `.dcx` stays compressed and Oodle is not needed.
`extract --recursive` and `describe` decompress, and load Oodle from the installed game.

**Keys are not included.** The tool needs the public key of each archive as a `.pem` file. The
community project [BinderKeys](https://github.com/JKAnderson/BinderKeys) (Apache-2.0) maintains them:
use its `EldenRing_PC/Key` folder and keep its `LICENSE` next to the keys if you redistribute them.

No game files are included. Only use this on a game you own. The original README follows, and the
original [license](#license) applies to the changes as well.

---

<a name="readme-top"></a>

<br />
<div align="center">

  [![Discussions][discussions-shield]][discussions-url]
  [![Contributors][contributors-shield]][contributors-url]
  [![Forks][forks-shield]][forks-url]
  ![MIT + Apache-2.0 License][license-shield]

  <h2 align="center">fstools</h2>

  <p align="center">
    Tools for FROMSOFTWARE
    <br />
    <a href="https://github.com/soulsmods/fstools-rs/discussions/categories/bug-reports">Report Bug</a>
    ·
    <a href="https://github.com/soulsmods/fstools-rs/discussions/categories/ideas">Request Feature</a>
  </p>
</div>

- [About The Project](#about-the-project)
  - [Built With](#built-with)
- [Features](#features)
- [Getting Started](#getting-started)
  - [Dependencies](#dependencies)
  - [Building from Source](#building-from-source)
- [Usage](#usage)
- [Contributing](#contributing)
- [License](#license)
- [Contact](#contact)
- [Acknowledgments](#acknowledgments)

<!-- ABOUT THE PROJECT -->
## About The Project

`fstools-rs` is a Rust-based toolkit for modding and analyzing FROMSOFTWARE games, supporting archive extraction, format conversion, and data analysis.

### Built With

* [Rust](https://rust-lang.org/)
* Many others...

<p align="right">(<a href="#readme-top">back to top</a>)</p>


## Features

- **Archive extraction**: Unpack DVDBNDs and BNDs from game data as fast as possible.
- **File analysis**: Offers tools for analysis of asset data structures, intended to aid in understanding underlying game mechanics and data relationships.


<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- GETTING STARTED -->
## Getting Started

### Dependencies

- Rust Programming Language: [Installation instructions](rust-install-instructions) are available at the official Rust language website.

### Building from Source

1. Clone the repository:
   ```shell
   git clone https://github.com/soulsmods/fstools-rs.git
   ```
2. Change into the repository directory:
   ```shell
   cd fstools-rs
   ```
3. Compile the project using Cargo:
   ```shell
   cargo build --release
   ```
   The resulting binaries are located in `target/release`.

## Usage

`fstools` is invoked via the command line, with each utility accessible through subcommands. For example, to recursively extract a BND within the DVDBNDs:

```shell
fstools-cli extract --recursive -o <destination_directory> [optional_dvdbnd_name]
```

Detailed documentation on subcommand parameters and options is available within the `--help` output.

<p align="right">(<a href="#readme-top">back to top</a>)</p>


<!-- CONTRIBUTING -->
## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md)

<!-- LICENSE -->
## License

Distributed under either the Apache Software License 2.0 or MIT License. See LICENSE-APACHE and LICENSE-MIT for more information.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- CONTACT -->
## Contact

Project Link: [https://github.com/soulsmods/fstools-rs](https://github.com/soulsmods/fstools-rs)

Discussions Board: [https://github.com/soulsmods/fstools-rs/discussions](https://github.com/soulsmods/fstools-rs/discussions)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## Acknowledgments

* [SoulsFormats](https://github.com/JKAnderson/SoulsFormats) - widely used and de-facto library for interacting with FROMSOFTWARE assets.
  
<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
<!-- https://www.markdownguide.org/basic-syntax/#reference-style-links -->
[buildtools-installer]: https://aka.ms/vs/17/release/vs_BuildTools.exe
[discussions-shield]: https://img.shields.io/github/discussions/soulsmods/fstools-rs
[discussions-url]: https://github.com/soulsmods/fstools-rs/discussions
[contributors-shield]: https://img.shields.io/github/contributors/soulsmods/fstools-rs.svg?style=flat
[contributors-url]: https://github.com/soulsmods/fstools-rs/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/soulsmods/fstools-rs.svg?style=flat
[forks-url]: https://github.com/soulsmods/fstools-rs/network/members
[stars-shield]: https://img.shields.io/github/stars/soulsmods/fstools-rs.svg?style=flat
[stars-url]: https://github.com/soulsmods/fstools-rs/stargazers
[issues-shield]: https://img.shields.io/github/issues/soulsmods/fstools-rs.svg?style=flat
[issues-url]: https://github.com/soulsmods/fstools-rs/issues
[license-shield]: https://img.shields.io/badge/license-MIT%2FApache--2.0-green?style=flat
[rust-install-instructions]: https://www.rust-lang.org/tools/install