//! Execução segura de processos externos.
//!
//! Sempre usa `Command` com argumentos separados — nunca um shell — o que
//! impede command injection (RNF007). No Windows, oculta a janela de console.

use std::ffi::OsStr;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::{Command, ExitStatus, Output, Stdio};

pub fn command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Executa e captura a saída (uso para chamadas curtas, como `--version`).
pub fn run_capture<I, S>(program: &Path, args: I) -> std::io::Result<Output>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    command(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
}

/// Drena a saída do processo até o fim, descartando mensagens de erro do motor.
pub fn run_with_lines(cmd: &mut Command, mut on_line: impl FnMut(&str)) -> io::Result<ExitStatus> {
    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    let output = child.stdout.take().expect("stdout configurado como pipe");
    for line in BufReader::new(output).split(b'\n') {
        match line {
            Ok(bytes) => {
                if let Ok(line) = std::str::from_utf8(&bytes) {
                    on_line(line);
                }
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        }
    }
    child.wait()
}
