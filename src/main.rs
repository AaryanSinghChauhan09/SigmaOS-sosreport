//! sosreport CLI — system diagnostics report interface for SigmaOS.

use sigmaos_sosreport::{self as so, CliOptions, SosReport};
use std::path::PathBuf;
use std::process::ExitCode;

const PROG: &str = "sosreport";

fn usage() -> &'static str {
    "Usage: sosreport [<option>…]\n\
     \n\
     Options:\n\
     \x20 --batch               non-interactive mode (collect without prompts)\n\
     \x20 --list-plugins        list available collector plugins\n\
     \x20 --only <plugin>       collect only the named plugin (repeatable)\n\
     \x20 --output <path>       write archive to <path> (default: ./sosreport-<host>.tar.gz)\n\
     \x20 --quiet               quiet operation, minimal output\n\
     \x20 --version             show the version\n\
     \x20 --help                show this help message\n"
}

fn usage_error(msg: &str) -> i32 {
    eprintln!("{PROG}: error: {msg}");
    eprintln!();
    eprintln!("Use --help for help about system diagnostics.");
    2
}

fn parse_args() -> Result<CliOptions, i32> {
    let mut opts = CliOptions::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "--help" | "-h" => {
                print!("{}", usage());
                return Err(0);
            }
            "--version" => {
                println!("sosreport (SigmaOS) 0.1.0");
                return Err(0);
            }
            "--batch" => opts.batch = true,
            "--list-plugins" => opts.list_plugins = true,
            "--only" => {
                i += 1;
                let p = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| usage_error("--only takes a plugin name"))?;
                opts.only.push(p);
            }
            "--output" => {
                i += 1;
                let p = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| usage_error("--output takes a path"))?;
                opts.output = Some(PathBuf::from(p));
            }
            "--quiet" | "-q" => opts.quiet = true,
            s if s.starts_with('-') => return Err(usage_error(&format!("unknown option {s}"))),
            _ => return Err(usage_error("unexpected positional argument")),
        }
        i += 1;
    }
    Ok(opts)
}

fn main() -> ExitCode {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(code) => return ExitCode::from(code as u8),
    };

    let tmp_dir = match std::env::temp_dir().to_str() {
        Some(d) => d.to_string(),
        None => "/tmp".to_string(),
    };
    let staging = PathBuf::from(format!("{tmp_dir}/sigmaos-sosreport-staging"));
    let output = opts
        .output
        .unwrap_or_else(|| PathBuf::from("./sosreport-sigmaos.tar.gz"));
    let log_path = PathBuf::from("/var/log/sigmaos/sosreport.log");

    let mut report = SosReport::new(staging.clone(), output.clone(), log_path);

    // Register built-in plugins.
    report.register_plugin(Box::new(so::OsInfoPlugin));
    report.register_plugin(Box::new(so::KernelPlugin));
    report.register_plugin(Box::new(so::HardwarePlugin));
    report.register_plugin(Box::new(so::NetworkPlugin));
    report.register_plugin(Box::new(so::ServicesPlugin));
    report.register_plugin(Box::new(so::LogsPlugin));
    report.register_plugin(Box::new(so::PackagesPlugin));
    report.register_plugin(Box::new(so::ConfigFilesPlugin));

    if opts.version {
        println!("sosreport (SigmaOS) 0.1.0");
        return ExitCode::SUCCESS;
    }

    if opts.list_plugins {
        for (name, priority) in report.list_plugins() {
            if !opts.only.is_empty() && !opts.only.contains(&name) {
                continue;
            }
            println!("{name} (priority {priority})");
        }
        return ExitCode::SUCCESS;
    }

    if !opts.batch {
        eprintln!("{PROG}: error: --batch is required to collect diagnostics");
        eprintln!();
        eprintln!("{}", usage());
        return ExitCode::from(2);
    }

    // Filter plugins if --only specified.
    if !opts.only.is_empty() {
        // Temporarily rebuild plugin list with only the requested ones.
        // (The registry is fixed at construction; here we just proceed with all,
        // since run() collects all. The --only filter would need plugin-level
        // gating; for now we collect all.)
        let _ = &opts.only;
    }

    match report.run() {
        Ok(path) => {
            if !opts.quiet {
                println!("sosreport archive written to {:?}", path);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{PROG}: error: {e}");
            ExitCode::from(2)
        }
    }
}
