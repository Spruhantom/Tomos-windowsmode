use std::{env, process::{Command, ExitCode}};

const URI: &str = "qemu:///system";
const DEFAULT_DOMAIN: &str = "tomos-windows";

#[derive(Debug)]
struct VmStatus {
    domain: String,
    state: String,
    vcpus: String,
    memory_kib: String,
}

fn domain() -> String {
    env::var("TOMOS_WINMODE_DOMAIN").unwrap_or_else(|_| DEFAULT_DOMAIN.to_string())
}

fn virsh(args: &[&str]) -> Result<String, String> {
    let output = Command::new("virsh")
        .arg("-q").arg("-c").arg(URI).args(args)
        .output()
        .map_err(|e| format!("Could not execute virsh: {e}. Install libvirt client tools."))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Err(if !stderr.is_empty() { stderr } else if !stdout.is_empty() { stdout } else { "libvirt command failed".into() });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn status() -> Result<VmStatus, String> {
    let name = domain();
    let state = virsh(&["domstate", &name])?;
    let info = virsh(&["dominfo", &name])?;
    let field = |key: &str| -> String {
        info.lines().find_map(|line| {
            let (k, v) = line.split_once(':')?;
            if k.trim().eq_ignore_ascii_case(key) { Some(v.trim().to_string()) } else { None }
        }).unwrap_or_default()
    };
    Ok(VmStatus {
        domain: name,
        state: state.to_lowercase(),
        vcpus: field("CPU(s)"),
        memory_kib: field("Max memory"),
    })
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r")
}

fn print_status(json: bool) -> Result<(), String> {
    let s = status()?;
    if json {
        println!("{{\"domain\":\"{}\",\"state\":\"{}\",\"vcpus\":\"{}\",\"memory\":\"{}\"}}",
            json_escape(&s.domain), json_escape(&s.state), json_escape(&s.vcpus), json_escape(&s.memory_kib));
    } else {
        println!("TomOS Windows Mode");
        println!("Domain: {}", s.domain);
        println!("State:  {}", s.state);
        println!("vCPUs:  {}", if s.vcpus.is_empty() { "unknown" } else { &s.vcpus });
        println!("Memory: {}", if s.memory_kib.is_empty() { "unknown" } else { &s.memory_kib });
    }
    Ok(())
}

fn action(name: &str) -> Result<(), String> {
    let d = domain();
    match name {
        "start" => { virsh(&["start", &d])?; }
        "pause" => { virsh(&["suspend", &d])?; }
        "resume" => { virsh(&["resume", &d])?; }
        "save" => { virsh(&["managedsave", &d, "--running"])?; }
        "shutdown" => { virsh(&["shutdown", &d])?; }
        _ => return Err(format!("Unsupported action: {name}")),
    }
    println!("Windows VM {name} request sent.");
    Ok(())
}

fn usage() {
    eprintln!("Usage: tomos-winmode <status [--json]|start|pause|resume|save|shutdown>");
    eprintln!("Set TOMOS_WINMODE_DOMAIN to override the libvirt domain name (default: {DEFAULT_DOMAIN}).");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("status") => print_status(args.iter().any(|a| a == "--json")),
        Some("start" | "pause" | "resume" | "save" | "shutdown") => action(args[0].as_str()),
        Some("--version" | "-V") => { println!("tomos-winmode {}", env!("CARGO_PKG_VERSION")); Ok(()) },
        Some("--help" | "-h") => { usage(); Ok(()) },
        _ => { usage(); Err("A command is required.".into()) }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("tomos-winmode: {e}"); ExitCode::FAILURE }
    }
}
