use std::{env, process::ExitCode};
use winmode_core::{VmAction, VmManager};
use winmode_libvirt::LibvirtBackend;

const URI: &str = "qemu:///system";
const DOMAIN: &str = "tomos-windows";

fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
fn usage() {
    eprintln!("Usage: tomos-winmode <status [--json]|start|pause|resume|save|shutdown>");
    eprintln!("TOMOS_WINMODE_DOMAIN overrides the domain (default: {DOMAIN}).");
    eprintln!("TOMOS_WINMODE_URI overrides the libvirt URI (default: {URI}).");
}
fn run(args: &[String]) -> Result<(), String> {
    let command = args
        .first()
        .map(String::as_str)
        .ok_or("A command is required.")?;
    if command == "-h" || command == "--help" {
        usage();
        return Ok(());
    }
    if command == "-V" || command == "--version" {
        println!("tomos-winmode {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let uri = env::var("TOMOS_WINMODE_URI").unwrap_or_else(|_| URI.into());
    let domain = env::var("TOMOS_WINMODE_DOMAIN").unwrap_or_else(|_| DOMAIN.into());
    let backend = LibvirtBackend::connect(&uri, &domain).map_err(|e| e.to_string())?;
    let manager = VmManager::new(backend);
    match command {
        "status" => {
            if args.iter().skip(1).any(|a| a != "--json") {
                return Err("Unsupported status option.".into());
            }
            let s = manager.status().map_err(|e| e.to_string())?;
            if args.iter().any(|a| a == "--json") {
                println!(
                    "{{\"domain\":\"{}\",\"state\":\"{}\",\"vcpus\":{},\"memory_kib\":{}}}",
                    escape(&s.domain),
                    s.state.as_str(),
                    s.vcpus.map_or("null".into(), |v| v.to_string()),
                    s.memory_kib.map_or("null".into(), |v| v.to_string())
                );
            } else {
                println!(
                    "TomOS Windows Mode\nDomain: {}\nState:  {}\nvCPUs:  {}\nMemory: {}",
                    s.domain,
                    s.state.as_str(),
                    s.vcpus.map_or("unknown".into(), |v| v.to_string()),
                    s.memory_kib
                        .map_or("unknown".into(), |v| format!("{v} KiB"))
                );
            }
        }
        "start" | "pause" | "resume" | "save" | "shutdown" => {
            let action = match command {
                "start" => VmAction::Start,
                "pause" => VmAction::Pause,
                "resume" => VmAction::Resume,
                "save" => VmAction::Save,
                "shutdown" => VmAction::Shutdown,
                _ => unreachable!(),
            };
            manager.perform(action).map_err(|e| e.to_string())?;
            println!(
                "Windows VM {command} request accepted; refresh status to confirm the transition."
            );
        }
        _ => {
            usage();
            return Err(format!("Unknown command: {command}"));
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tomos-winmode: {e}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_escape_handles_controls() {
        assert_eq!(escape("a\\b\"c\nd"), "a\\\\b\\\"c\\nd");
    }
}
