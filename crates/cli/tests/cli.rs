//! Runs the CLI against small archives generated here. No game data or game keys are involved.
#![allow(clippy::unwrap_used)]

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use fstools_dvdbnd::Name;
use rsa::{
    pkcs1::{EncodeRsaPublicKey, LineEnding},
    traits::{PrivateKeyParts, PublicKeyParts},
    BigUint, RsaPrivateKey,
};
use tempfile::TempDir;

const BASE: [&str; 5] = ["Data0", "Data1", "Data2", "Data3", "sd/sd"];

struct Fixture {
    dir: TempDir,
    key: RsaPrivateKey,
}

impl Fixture {
    /// A game that has the base archives but not the optional DLC ones.
    fn new() -> Self {
        let fixture = Self {
            dir: tempfile::tempdir().unwrap(),
            key: RsaPrivateKey::new(&mut rand::thread_rng(), 512).unwrap(),
        };
        for name in BASE {
            fixture.archive(name, &[]);
        }
        fixture.archive("Data0", &[("/msg/test/menu.bin", b"base")]);
        fixture
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Write `name`.bhd, `name`.bdt and the matching public key.
    fn archive(&self, name: &str, files: &[(&str, &[u8])]) {
        let mut toc = Vec::new();
        let mut data = Vec::new();
        for (path, content) in files {
            let size = content.len() as u32;
            toc.extend(Name::from(path).0.to_le_bytes());
            toc.extend(size.to_le_bytes());
            toc.extend(size.to_le_bytes());
            toc.extend((data.len() as u64).to_le_bytes());
            toc.extend([0; 16]); // no digest, not encrypted
            data.extend_from_slice(content);
        }

        const TOC_OFFSET: u32 = 28;
        let mut header = b"BHD5\xff\0\0\0".to_vec();
        for value in [
            1,
            TOC_OFFSET + 8 + toc.len() as u32,
            1, // buckets
            TOC_OFFSET,
            0, // salt length
            files.len() as u32,
            TOC_OFFSET + 8,
        ] {
            header.extend(value.to_le_bytes());
        }
        header.extend(toc);

        let bhd = self
            .path()
            .join("install/Game")
            .join(name)
            .with_extension("bhd");
        fs::create_dir_all(bhd.parent().unwrap()).unwrap();
        fs::write(&bhd, self.encrypt(&header)).unwrap();
        fs::write(bhd.with_extension("bdt"), data).unwrap();

        let keys = self.path().join("keys");
        fs::create_dir_all(&keys).unwrap();
        fs::write(
            keys.join(bhd.file_name().unwrap()).with_extension("pem"),
            self.key
                .to_public_key()
                .to_pkcs1_pem(LineEnding::LF)
                .unwrap(),
        )
        .unwrap();
    }

    fn encrypt(&self, data: &[u8]) -> Vec<u8> {
        let input_size = self.key.size();
        data.chunks((self.key.n().bits() - 1) / 8)
            .flat_map(|chunk| {
                let mut block = chunk.to_vec();
                block.resize((self.key.n().bits() - 1) / 8, 0);
                let encrypted = BigUint::from_bytes_be(&block)
                    .modpow(self.key.d(), self.key.n())
                    .to_bytes_be();
                let mut output = vec![0; input_size - encrypted.len()];
                output.extend(encrypted);
                output
            })
            .collect()
    }

    fn run(&self, output: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_fstools_cli"))
            .current_dir(self.path())
            .args(["--game-path", "install/Game", "--keys-path", "keys"])
            .args(args)
            .args(["-o", output])
            .output()
            .unwrap()
    }
}

fn assert_fails(output: &Output, message: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "unexpected success");
    assert!(stderr.contains(message), "unexpected error: {stderr}");
}

#[test]
fn get_writes_only_the_named_files_and_keeps_their_folders() {
    let fixture = Fixture::new();
    fixture.archive(
        "DLC",
        &[
            ("/msg/test/menu_dlc.bin", b"dlc"),
            ("/msg/test/menu_dlc.bin.bak", b"similar name"),
        ],
    );

    let output = fixture.run(
        "out",
        &["get", r"\MSG\test\menu_dlc.bin", "/msg/test/menu.bin"],
    );

    assert!(output.status.success(), "{output:?}");
    let folder = fixture.path().join("out/msg/test");
    assert_eq!(fs::read(folder.join("menu_dlc.bin")).unwrap(), b"dlc");
    assert_eq!(fs::read(folder.join("menu.bin")).unwrap(), b"base");
    assert_eq!(fs::read_dir(folder).unwrap().count(), 2);
}

#[test]
fn a_missing_file_fails_without_writing_anything() {
    let fixture = Fixture::new();

    let output = fixture.run("out", &["get", "/msg/test/menu.bin", "/msg/test/men"]);
    assert_fails(&output, "not found in the game archives: /msg/test/men");
    assert!(!fixture.path().join("out").exists());

    let output = fixture.run("out", &["extract", "no such file"]);
    assert_fails(&output, "no files matched");
}

#[test]
fn output_inside_the_game_folder_is_refused() {
    let fixture = Fixture::new();

    for output in ["install/Game/out", "install", "out/../install/new/out"] {
        for command in [&["get", "/msg/test/menu.bin"][..], &["extract"]] {
            assert_fails(&fixture.run(output, command), "refusing to write");
        }
    }
    assert!(!fixture.path().join("install/Game/out").exists());
    assert!(!fixture.path().join("install/msg").exists());
}

#[test]
fn a_missing_key_names_the_file() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.path().join("keys/Data2.pem")).unwrap();

    assert_fails(
        &fixture.run("out", &["get", "/msg/test/menu.bin"]),
        "Data2.pem",
    );
}
