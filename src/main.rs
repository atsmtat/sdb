use nix::sys::ptrace;
use nix::sys::wait::waitpid;
use nix::unistd::{ForkResult, Pid, execvp, fork};

use std::ffi::CString;

fn attach() -> Result<Pid, String> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() == 3 && args[1] == "-p" {
        match args[2].parse::<i32>() {
            Ok(p) if p > 0 => {
                let pid = Pid::from_raw(p);
                ptrace::attach(pid).map_err(|e| format!("Could not attach: {e}"))?;
                return Ok(pid);
            }
            _ => return Err(String::from("Invalid pid")),
        }
    } else if args.len() == 2 {
        let exec_name =
            CString::new(args[1].as_str()).map_err(|e| format!("Invalid executable name: {e}"))?;

        match unsafe { fork() } {
            Ok(ForkResult::Child) => {
                ptrace::traceme().map_err(|e| format!("Tracing failed: {e}"))?;
                execvp(&exec_name, &[&exec_name]).map_err(|e| format!("Exec failed: {e}"))?;
            }
            Ok(ForkResult::Parent { child, .. }) => {
                return Ok(child);
            }
            Err(e) => return Err(format!("Failed to fork: {e}")),
        }
    }
    Err(String::from("Usage: sdb EXECUTABLE | -p PID"))
}

fn main() -> Result<(), String> {
    let attached = attach()?;
    waitpid(attached, None).map_err(|e| format!("Failed to wait: {e}"))?;
    println!("sdb>");
    Ok(())
}
