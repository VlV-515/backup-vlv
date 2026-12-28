//! Archives with a password, in the public format of age, version 1.
//!
//! Any tool of age opens them, and a wrong password or a changed byte never passes as good.

use crate::error::{AppError, Result};
use age::secrecy::SecretString;
use age::stream::{StreamReader, StreamWriter};
use age::{DecryptError, Decryptor, Encryptor, Identity, Recipient, scrypt};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

pub type Password = SecretString;

/// What the name of an archive with a password ends with, after `.tar.gz`.
pub const ENDING: &str = ".age";
/// How hard it is to try passwords: 2^18 is what age uses, about half a second each.
const WORK: u8 = if cfg!(test) { 8 } else { 18 };
/// A damaged file cannot ask for more memory than this.
const MOST_WORK: u8 = 20;
const SHORTEST: usize = 8;
const CHUNK: usize = 1 << 20;

/// Whether it can be the password of the backups.
pub fn check(text: &str) -> Result<()> {
    if text.chars().count() < SHORTEST || text.contains(['\n', '\r']) {
        return Err(AppError::new("short_password", ""));
    }
    Ok(())
}

pub fn is_encrypted(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == &ENDING[1..])
}

/// Where an archive is written.
pub enum Sink {
    Plain(BufWriter<File>),
    Encrypted(Box<StreamWriter<BufWriter<File>>>),
}

impl Sink {
    pub fn new(file: File, password: Option<&Password>) -> std::io::Result<Self> {
        let file = BufWriter::with_capacity(CHUNK, file);
        let Some(password) = password else { return Ok(Self::Plain(file)) };
        let mut recipient = scrypt::Recipient::new(password.clone());
        recipient.set_work_factor(WORK);
        let encryptor = Encryptor::with_recipients(std::iter::once(&recipient as &dyn Recipient));
        let encryptor = encryptor.map_err(|e| std::io::Error::other(e.to_string()))?;
        Ok(Self::Encrypted(Box::new(encryptor.wrap_output(file)?)))
    }

    /// Without this, the end is missing and nothing can open it.
    pub fn finish(self) -> std::io::Result<File> {
        let file = match self {
            Self::Plain(file) => file,
            Self::Encrypted(writer) => writer.finish()?,
        };
        file.into_inner().map_err(std::io::IntoInnerError::into_error)
    }
}

impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(file) => file.write(bytes),
            Self::Encrypted(writer) => writer.write(bytes),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Plain(file) => file.flush(),
            Self::Encrypted(writer) => writer.flush(),
        }
    }
}

/// An archive that is read, already without its password.
pub enum Opened<R: Read> {
    Plain(BufReader<R>),
    Encrypted(Box<StreamReader<BufReader<R>>>),
}

impl<R: Read> Read for Opened<R> {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(file) => file.read(into),
            Self::Encrypted(reader) => reader.read(into),
        }
    }
}

/// Opens it with the first password that works, or says `locked`. `start` opens the file from its beginning.
pub fn open<R: Read>(encrypted: bool, passwords: &[Password], start: impl Fn() -> std::io::Result<R>) -> Result<Opened<R>> {
    let damaged = |text: String| AppError::new("damaged", text);
    let buffered = || start().map(|file| BufReader::with_capacity(CHUNK, file)).map_err(|e| damaged(e.to_string()));
    if !encrypted {
        return Ok(Opened::Plain(buffered()?));
    }
    for password in passwords {
        let mut identity = scrypt::Identity::new(password.clone());
        identity.set_max_work_factor(MOST_WORK);
        let decryptor = Decryptor::new(buffered()?).map_err(|e| damaged(e.to_string()))?;
        match decryptor.decrypt(std::iter::once(&identity as &dyn Identity)) {
            Ok(reader) => return Ok(Opened::Encrypted(Box::new(reader))),
            Err(DecryptError::DecryptionFailed | DecryptError::KeyDecryptionFailed | DecryptError::NoMatchingKeys) => {}
            Err(error) => return Err(damaged(error.to_string())),
        }
    }
    Err(AppError::new("locked", ""))
}

/// Whether one of these passwords opens it.
pub fn opens(path: &Path, passwords: &[Password]) -> Result<()> {
    open(is_encrypted(path), passwords, || File::open(path)).map(|_| ())
}

/// `backup-vlv --decrypt FILE`: the password is the first line of the input, and the archive goes to the output.
/// The rescue script uses it. Ends with 1 if the password is wrong and with 2 for anything else.
pub fn decrypt_to_output(path: &Path) -> i32 {
    let run = || -> Result<()> {
        let mut password = String::new();
        std::io::stdin().read_line(&mut password)?;
        let password = Password::from(password.trim_end_matches(['\n', '\r']).to_owned());
        let mut archive = open(true, &[password], || File::open(path))?;
        let mut output = std::io::stdout().lock();
        std::io::copy(&mut archive, &mut output)?;
        Ok(output.flush()?)
    };
    match run() {
        Ok(()) => 0,
        Err(error) if error.code == "locked" => 1,
        Err(error) => {
            eprintln!("Backup vlv: {error}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_password_opens_it_and_no_change_passes() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.tar.gz.age");
        let [right, wrong] = ["contraseña 🌊", "contraseña"].map(|text| Password::from(text.to_owned()));
        let text: Vec<u8> = (0..200_000u32).flat_map(u32::to_le_bytes).collect();
        let mut sink = Sink::new(File::create(&path).unwrap(), Some(&right)).unwrap();
        sink.write_all(&text).unwrap();
        sink.finish().unwrap();

        let read = |passwords: &[Password]| -> Result<Vec<u8>> {
            let mut out = Vec::new();
            open(is_encrypted(&path), passwords, || File::open(&path))?.read_to_end(&mut out)?;
            Ok(out)
        };
        assert!(read(&[wrong.clone(), right.clone()]).unwrap() == text);
        assert_eq!(read(&[wrong]).unwrap_err().code, "locked");
        assert_eq!(read(&[]).unwrap_err().code, "locked");

        let good = std::fs::read(&path).unwrap();
        assert!(!good.windows(16).any(|part| part == &text[4000..4016]));
        let mut flipped = good.clone();
        flipped[good.len() / 2] ^= 1;
        // The third ends exactly where a block of age does.
        let block = good.len() - (text.len() % 65536 + 16);
        for bad in [&flipped[..], &good[..good.len() - 1], &good[..block], &good[..40], &[]] {
            std::fs::write(&path, bad).unwrap();
            assert!(read(std::slice::from_ref(&right)).is_err());
        }
    }

    #[test]
    fn a_short_password_is_not_enough() {
        for wrong in ["", "1234567", "12345678\n"] {
            assert_eq!(check(wrong).unwrap_err().code, "short_password");
        }
        assert!(check("ñandú 12").is_ok());
    }
}
