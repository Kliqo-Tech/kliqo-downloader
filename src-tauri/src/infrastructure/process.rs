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

/// Drena stdout e encerra a árvore do motor quando o download é cancelado.
pub fn run_with_lines(
    mut cmd: Command,
    cancelled: impl Fn() -> bool,
    mut on_line: impl FnMut(&str),
) -> io::Result<ExitStatus> {
    use process_wrap::std::CommandWrap;
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::time::Duration;

    cmd.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut command = CommandWrap::from(cmd);
    #[cfg(unix)]
    command.wrap(process_wrap::std::ProcessGroup::leader());
    #[cfg(windows)]
    {
        command.wrap(process_wrap::std::CreationFlags(0x0800_0000));
        command.wrap(process_wrap::std::JobObject);
    }
    let mut child = command.spawn()?;
    let output = child.stdout().take().expect("stdout configurado como pipe");
    let (sender, receiver) = mpsc::sync_channel(16);
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(output).split(b'\n') {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let interval = Duration::from_millis(100);
    let result = loop {
        if cancelled() {
            let _ = child.kill();
            break Err(io::ErrorKind::Interrupted.into());
        }
        match receiver.recv_timeout(interval) {
            Ok(Ok(bytes)) => {
                if let Ok(line) = std::str::from_utf8(&bytes) {
                    on_line(line);
                }
            }
            Ok(Err(error)) => {
                let _ = child.kill();
                break Err(error);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => match child.try_wait() {
                Ok(None) => std::thread::sleep(interval),
                Ok(Some(status)) => break Ok(status),
                Err(error) => {
                    let _ = child.kill();
                    break Err(error);
                }
            },
        }
    };
    drop(receiver);
    let _ = reader.join();
    result
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn cancels_a_silent_process() {
        let mut cmd = command(Path::new("/bin/sleep"));
        cmd.arg("10");
        let start = Instant::now();
        let result = run_with_lines(
            cmd,
            || start.elapsed() >= Duration::from_millis(200),
            |_| {},
        );
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}
