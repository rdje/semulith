//! A person at the terminal types to the program while it runs (`P6-LINUX.4`).
//!
//! What was typed is written down as a script ([`super::script`]) with the step at which each key
//! reached the board, so `--serial-script` gives the same run again without anybody at the terminal.
use std::fs::File;
use std::io::{IsTerminal, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};

/// Ctrl-] ends the run. Every other key goes to the program, Ctrl-C too.
const LEAVE: u8 = 0x1D;

pub struct Live {
    keys: Receiver<Vec<u8>>,
    record: File,
    _terminal: Option<Raw>,
}

/// What a look at the keyboard found.
pub enum Look {
    Typed(Vec<u8>),
    Leave,
}

impl Live {
    /// Listen to standard input and write what comes to a new file at `path`.
    ///
    /// # Errors
    /// The file is there already or cannot be made, or the terminal cannot be prepared.
    pub fn open(path: &str) -> std::io::Result<Self> {
        let terminal = Raw::enter()?;
        let mut record = File::create_new(path)?;
        writeln!(
            record,
            "# typed while the program ran; `semulith board run --serial-script` plays it again"
        )?;
        let (to, keys) = channel();
        std::thread::spawn(move || {
            let mut keyboard = std::io::stdin().lock();
            let mut some = [0; 256];
            // The end of the input is not the end of the run: nothing more is typed.
            while let Ok(count @ 1..) = keyboard.read(&mut some) {
                if to.send(some[..count].to_vec()).is_err() {
                    return;
                }
            }
        });
        Ok(Self {
            keys,
            record,
            _terminal: terminal,
        })
    }

    /// What was typed since the last look.
    pub fn look(&mut self) -> Look {
        let typed: Vec<u8> = self.keys.try_iter().flatten().collect();
        if typed.contains(&LEAVE) {
            return Look::Leave;
        }
        Look::Typed(typed)
    }

    /// `keys` reach the board at `step`.
    pub fn write_down(&mut self, step: u64, keys: &[u8]) -> std::io::Result<()> {
        if keys.is_empty() {
            return Ok(());
        }
        let digits: Vec<String> = keys.iter().map(|key| format!("{key:02x}")).collect();
        writeln!(self.record, "at {step}\nkeys {}", digits.join(" "))
    }
}

/// The terminal passes each key on at once and shows none of them; the program does that. It is put
/// back when this goes away.
struct Raw(String);

impl Raw {
    fn enter() -> std::io::Result<Option<Self>> {
        if !std::io::stdin().is_terminal() {
            return Ok(None);
        }
        let before = stty(&["-g"])?;
        let raw = Self(before.trim().to_owned());
        // Output keeps its line ends, for what this command says itself.
        stty(&["raw", "opost", "onlcr", "-echo"])?;
        Ok(Some(raw))
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        // GNU's stty can report a failure here after it has done all it was asked, so the terminal
        // itself is asked.
        let done = stty(&[&self.0]);
        if !stty(&["-g"]).is_ok_and(|now| now.trim() == self.0) {
            eprintln!("board run: the terminal is not as it was; `stty sane` repairs it: {done:?}");
        }
    }
}

fn stty(arguments: &[&str]) -> std::io::Result<String> {
    let mut command = Command::new("stty");
    let done = command.args(arguments).stdin(Stdio::inherit()).output()?;
    if !done.status.success() {
        let why = String::from_utf8_lossy(&done.stderr);
        return Err(std::io::Error::other(why.trim().to_owned()));
    }
    Ok(String::from_utf8_lossy(&done.stdout).into_owned())
}
