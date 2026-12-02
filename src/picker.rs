use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::finder;
use crate::session::{Role, Session, Transport};

const PRINTING_TO: &str = r#"out=$1; shift; "$@" >"$out""#;
const FZF_PRINTS_ONE_LINE: [&str; 4] = [
    "--no-expect",
    "--no-print-query",
    "--no-read0",
    "--no-print0",
];

const READING_FROM: &str = r#"out=$1; shift
if "$1" --accept-nth=.. --version </dev/null >/dev/null 2>&1; then set -- "$@" --accept-nth=..; fi
"$@" <"${out%/*}/listed" >"$out""#;

const LISTING_INTO: &str = r#"out=$1; here=$2; n=$3; shift 3
listed="${out%/*}/listed"
mkfifo "$listed" || exit 126
(
  shift "$n"
  [ -z "$here" ] || printf '%s\n' "$here"
  streaming=
  case $(awk -W version </dev/null 2>&1) in mawk*) streaming='-W interactive' ;; esac
  { printf '%s\n' "$here"; "$@" </dev/null 2>/dev/null; } |
    awk $streaming 'NR == 1 { seen[$0] = 1; next } $0 != "" && !seen[$0]++ { print; fflush() }'
) >"$listed" &
for argument do
  shift
  [ "$n" -gt 0 ] && set -- "$@" "$argument"
  n=$((n - 1))
done
typed="${out%/*}/typed"
[ -f "$typed" ] || typed=
case $typed in
"" | *"'"* | *\\* | *"{"*) ;;
*)
  bind="--bind=enter:transform:sh '$typed' {q}"
  if "$1" "$bind" --version </dev/null >/dev/null 2>&1; then set -- "$@" "$bind"; fi
  ;;
esac
"$@" <"$listed" >"$out""#;

const PLACES: &str = r#"zoxide=$1 projects=$2
if command -v "$zoxide" >/dev/null 2>&1; then "$zoxide" query --list; fi
if [ -n "$projects" ]; then
  QUOTING_STYLE=literal ls -t -- "$projects"/*/*.jsonl 2>/dev/null |
    awk '{ folder = $0; sub(/\/[^\/]*$/, "", folder) } !seen[folder]++' |
    awk '{ file = $0; read = 0
      while (read < 65536 && (getline line < file) > 0) {
        read += length(line) + 1
        if (match(line, /"cwd":"[^"\\]*"/)) { print substr(line, RSTART + 7, RLENGTH - 8); break }
      }
      close(file) }' |
    while IFS= read -r cwd; do
      if [ -d "$cwd" ]; then printf '%s\n' "$cwd"; fi
    done
fi
here=${PWD%/}
for sub in */; do
  if [ -d "$sub" ]; then printf '%s\n' "$here/${sub%/}"; fi
done"#;

pub fn places(zoxide: &str, projects: Option<&Path>) -> Vec<String> {
    let projects = projects.and_then(Path::to_str).unwrap_or_default();
    ["/bin/sh", "-c", PLACES, "harbour-places", zoxide, projects]
        .map(String::from)
        .to_vec()
}

pub const TYPED: &str = r#"#!/bin/sh
case $1 in
*' '*) echo accept; exit ;;
'~/'*) [ -n "$HOME" ] && path=$HOME/${1#'~/'} || path= ;;
/* | ./* | ../*) path=$1 ;;
*) echo accept; exit ;;
esac
if [ -n "$path" ] && [ -d "$path" ]; then echo print-query; else echo accept-or-print-query; fi
"#;

pub fn offer_typed(directory: &Path) {
    let typed = directory.join("typed");
    let offered = fs::write(&typed, TYPED)
        .and_then(|()| fs::set_permissions(&typed, fs::Permissions::from_mode(0o600)));
    if offered.is_err() {
        let _ = fs::remove_file(&typed);
    }
}

pub enum Picker {
    Command(Vec<String>),
    Fuzzy {
        fzf: Vec<String>,
        list: Vec<String>,
        here_first: bool,
        required: bool,
        home: Option<PathBuf>,
        typed_paths: bool,
    },
    Listed {
        fzf: Vec<String>,
        lines: Vec<u8>,
    },
}

impl Picker {
    pub fn program(&self) -> &str {
        match self {
            Picker::Command(command) => &command[0],
            Picker::Fuzzy { fzf, .. } | Picker::Listed { fzf, .. } => &fzf[0],
        }
    }

    pub fn command(&self, from: &Path, output: &Path) -> Vec<OsString> {
        match self {
            Picker::Command(command) => wrapping(PRINTING_TO, output, &[], command),
            Picker::Fuzzy {
                fzf,
                list,
                here_first,
                ..
            } => {
                let here = if *here_first {
                    from.as_os_str().to_owned()
                } else {
                    OsString::new()
                };
                let mut command = fzf.clone();
                command.extend(FZF_PRINTS_ONE_LINE.map(String::from));
                let before = [here, command.len().to_string().into()];
                command.extend(list.iter().cloned());
                wrapping(LISTING_INTO, output, &before, &command)
            }
            Picker::Listed { fzf, .. } => {
                let mut command = fzf.clone();
                command.extend(FZF_PRINTS_ONE_LINE.map(String::from));
                command.extend(finder::OPTIONS.map(String::from));
                wrapping(READING_FROM, output, &[], &command)
            }
        }
    }
}

pub struct Pick {
    session: Session,
    program: String,
    failing: &'static [u32],
    output: PathBuf,
    from: PathBuf,
    home: Option<PathBuf>,
    listed: bool,
    _scratch: TempDir,
}

pub enum Picked {
    Cancelled,
    Chosen(PathBuf),
    Line(Vec<u8>),
    Refused(String),
}

impl Pick {
    pub fn open(
        picker: &Picker,
        from: &Path,
        temporary: &Path,
        rows: u16,
        cols: u16,
        transport: Transport,
    ) -> io::Result<Option<Pick>> {
        let scratch = tempfile::Builder::new()
            .prefix("harbour-pick")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(temporary)?;
        let output = scratch.path().join("picked");
        match (picker, startable(picker.program(), from)) {
            (
                Picker::Fuzzy {
                    required: false, ..
                },
                Err(_),
            ) => return Ok(None),
            (_, Err(error)) => return Err(error),
            (_, Ok(())) => {}
        }
        if let Picker::Listed { lines, .. } = picker {
            fs::write(scratch.path().join("listed"), lines).map_err(listing)?;
        }
        if let Picker::Fuzzy {
            typed_paths: true, ..
        } = picker
        {
            offer_typed(scratch.path());
        }
        let wrapped = picker.command(from, &output);
        let session = Session::start(transport, Role::Picker, &wrapped, from, rows, cols)?;
        Ok(Some(Pick {
            session,
            program: picker.program().to_string(),
            failing: match picker {
                Picker::Command(_) => &[126, 127],
                Picker::Fuzzy { .. } | Picker::Listed { .. } => &[2, 126, 127],
            },
            output,
            from: from.to_path_buf(),
            home: match picker {
                Picker::Fuzzy { home, .. } => home.clone(),
                Picker::Command(_) | Picker::Listed { .. } => None,
            },
            listed: matches!(picker, Picker::Listed { .. }),
            _scratch: scratch,
        }))
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        self.session.resize(rows, cols);
    }

    pub fn picked(&mut self) -> Option<Picked> {
        let status = self.session.exit()?;
        let code = status.exit_code();
        if self.failing.contains(&code) {
            return Some(Picked::Refused(format!(
                "Could not start {}: it exited with {code}",
                self.program
            )));
        }
        if !status.success() {
            return Some(Picked::Cancelled);
        }
        let printed = fs::read(&self.output).unwrap_or_default();
        let line = printed
            .split(|byte| *byte == b'\n')
            .next()
            .unwrap_or_default();
        if line.is_empty() {
            return Some(Picked::Cancelled);
        }
        if self.listed {
            return Some(Picked::Line(line.to_vec()));
        }
        let chosen = match (&self.home, line.strip_prefix(b"~/")) {
            (Some(home), Some(rest)) => home.join(OsStr::from_bytes(rest)),
            _ => self.from.join(OsStr::from_bytes(line)),
        };
        Some(Picked::Chosen(chosen.canonicalize().unwrap_or(chosen)))
    }
}

fn wrapping(script: &str, output: &Path, before: &[OsString], command: &[String]) -> Vec<OsString> {
    let mut wrapped: Vec<OsString> = vec![
        "/bin/sh".into(),
        "-c".into(),
        script.into(),
        "harbour-picker".into(),
        output.as_os_str().to_owned(),
    ];
    wrapped.extend(before.iter().cloned());
    wrapped.extend(command.iter().map(OsString::from));
    wrapped
}

fn startable(program: &str, from: &Path) -> io::Result<()> {
    if program.contains('/') {
        return if executable(&from.join(program)) {
            Ok(())
        } else {
            Err(io::Error::other("not an executable file"))
        };
    }
    let path = env::var_os("PATH").unwrap_or_default();
    if env::split_paths(&path).any(|directory| executable(&from.join(directory).join(program))) {
        Ok(())
    } else {
        Err(io::Error::other("is it installed and on PATH?"))
    }
}

pub(crate) fn executable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[derive(Debug)]
struct Listing(io::Error);

impl fmt::Display for Listing {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "Could not list the sessions: {}", self.0)
    }
}

impl std::error::Error for Listing {}

pub fn listing(error: io::Error) -> io::Error {
    io::Error::new(error.kind(), Listing(error))
}

pub fn is_listing(error: &io::Error) -> bool {
    error.get_ref().is_some_and(|inner| inner.is::<Listing>())
}
