use std::{
    error::Error,
    path::{Path, PathBuf},
};

use clap::{Parser, Subcommand, ValueEnum};
use fstools_dvdbnd::{DvdBnd, FileKeyProvider};
use fstools_elden_ring_support::load_dvd_bnd;

use crate::{
    describe::{describe_bnd, describe_entryfilelist, describe_matbin},
    extract::extract,
    get::{ensure_outside_game, get},
};

mod describe;
mod extract;
mod get;
mod repl;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[arg(long, env("ER_PATH"))]
    pub game_path: PathBuf,

    /// Path to a folder with the public key of each archive, e.g. `Data0.pem`. Defaults to the
    /// `keys` folder next to this program.
    #[arg(long, env("ER_KEYS_PATH"))]
    pub keys_path: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Action,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum AssetType {
    Bnd,
    EntryFileList,
    Matbin,
}

#[derive(Debug, Subcommand)]
pub enum Action {
    /// Describe the asset with a given type and name.
    Describe {
        #[arg(value_enum)]
        ty: AssetType,

        name: String,
    },
    /// Extract the contents of the DVDBND.
    Extract {
        /// Extract the contents of BNDs inside the DVDBND?
        #[arg(short, long)]
        recursive: bool,

        /// A file name filter applied to files being extracted.
        filter: Option<String>,

        /// Path to a folder that files will be extracted to.
        #[arg(short, long, default_value("./extract"))]
        output_path: PathBuf,
    },

    /// Extract single files by their exact path, e.g. `/msg/engus/menu.msgbnd.dcx`.
    Get {
        #[arg(required = true)]
        paths: Vec<String>,

        /// Path to a folder that files will be extracted to.
        #[arg(short, long, default_value("./extract"))]
        output_path: PathBuf,
    },

    Repl,
}

impl Action {
    pub fn run(self, dvd_bnd: &DvdBnd, game_path: &Path) -> Result<(), Box<dyn Error>> {
        match self {
            Action::Describe {
                ty: AssetType::Bnd,
                name,
            } => {
                describe_bnd(dvd_bnd, &name)?;
            }
            Action::Describe {
                ty: AssetType::EntryFileList,
                name,
            } => {
                describe_entryfilelist(dvd_bnd, &name)?;
            }
            Action::Describe {
                ty: AssetType::Matbin,
                name,
            } => {
                describe_matbin(dvd_bnd, &name)?;
            }
            Action::Extract {
                recursive,
                filter,
                output_path,
            } => {
                ensure_outside_game(game_path, &output_path)?;
                extract(dvd_bnd, recursive, filter, output_path)?;
            }
            Action::Get { paths, output_path } => {
                ensure_outside_game(game_path, &output_path)?;
                get(dvd_bnd, &paths, &output_path)?;
            }
            Action::Repl => {
                repl::begin(dvd_bnd, game_path)?;
            }
        }

        Ok(())
    }
}

pub fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let Cli {
        game_path,
        keys_path,
        command: action,
    } = cli;
    let keys_path = match keys_path {
        Some(path) => path,
        None => std::env::current_exe()?.with_file_name("keys"),
    };

    let dvd_bnd = load_dvd_bnd(game_path.clone(), FileKeyProvider::new(keys_path))?;
    action.run(&dvd_bnd, &game_path)?;

    Ok(())
}
