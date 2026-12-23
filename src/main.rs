use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use ffzip_rs::{compress, extract};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn usage(argv0: &str) -> ! {
	eprintln!("usage: {argv0} [-j threads] [-l|--level 0..9] c <archive.zip> <path>...");
	eprintln!("\t{argv0} [-j threads] x <archive.zip> [outdir]");
	eprintln!("\t{argv0} --help | --version");
	process::exit(2);
}

fn help(argv0: &str) -> ! {
	println!("ffzip {}", VERSION);
	println!("Parallel ZIP compression and extraction");
	println!();
	println!("usage:");
	println!("\t{argv0} [-j threads] [-l|--level 0..9] c <archive.zip> <path>...");
	println!("\t{argv0} [-j threads] x <archive.zip> [outdir]");
	println!("\t{argv0} --help | --version");
	println!();
	println!("options:");
	println!("\t-j, --threads N    worker threads (default: available CPUs)");
	println!("\t-l, --level N      compression level 0..=9 (default: 9)");
	println!("\t-h, --help         show this help");
	println!("\t-V, --version      show version");
	println!();
	println!("commands:");
	println!("\tc                  create a ZIP archive from files and directories");
	println!("\tx                  extract a ZIP archive (default outdir: .)");
	process::exit(0);
}

fn check_inputs(archive: &Path, files: &[PathBuf]) -> Result<(), String> {
	let archive_abs = fs::canonicalize(archive).ok();
	for file in files {
		let meta = fs::metadata(file)
			.map_err(|e| format!("{}: {}", file.display(), e))?;
		if !meta.is_file() && !meta.is_dir() {
			return Err(format!("not a regular file or directory: {}", file.display()));
		}
		if archive_abs.is_some() && fs::canonicalize(file).ok() == archive_abs {
			return Err(format!("archive would overwrite input: {}", file.display()));
		}
	}
	Ok(())
}

fn main() {
	let mut args = std::env::args_os();
	let argv0 = args
		.next()
		.and_then(|arg| arg.into_string().ok())
		.unwrap_or_else(|| "ffzip".to_string());
	let args: Vec<OsString> = args.collect();
	let mut nthreads = std::thread::available_parallelism()
		.map(|n| n.get())
		.unwrap_or(1);
	let mut level = None;
	let mut ai = 0;
	while ai < args.len() {
		let Some(arg) = args[ai].to_str() else {
			usage(&argv0);
		};
		match arg {
			"-h" | "--help" => help(&argv0),
			"-V" | "--version" => {
				println!("ffzip {}", VERSION);
				process::exit(0);
			}
			"-j" | "--threads" => {
				let Some(value) = args.get(ai + 1).and_then(|v| v.to_str()) else {
					usage(&argv0);
				};
				nthreads = value.parse().unwrap_or_else(|_| usage(&argv0));
				ai += 2;
			}
			"-l" | "--level" => {
				let Some(value) = args.get(ai + 1).and_then(|v| v.to_str()) else {
					usage(&argv0);
				};
				match value.parse::<u32>() {
					Ok(n @ 0..=9) => level = Some(n),
					_ => usage(&argv0),
				}
				ai += 2;
			}
			"--" => {
				ai += 1;
				break;
			}
			_ => break,
		}
	}
	if args.len() - ai < 2 {
		usage(&argv0);
	}
	let Some(cmd) = args[ai].to_str() else {
		usage(&argv0);
	};
	let archive = PathBuf::from(args[ai + 1].as_os_str());
	let result = match cmd {
		"c" => {
			if args.len() - ai < 3 {
				usage(&argv0);
			}
			let files: Vec<PathBuf> = args[ai + 2..]
				.iter()
				.map(|arg| PathBuf::from(arg.as_os_str()))
				.collect();
			if let Err(e) = check_inputs(&archive, &files) {
				eprintln!("ffzip: {}", e);
				process::exit(1);
			}
			compress(&archive, &files, nthreads.max(1), level.unwrap_or(9))

		}
		"x" => {
			if level.is_some() || args.len() - ai > 3 {
				usage(&argv0);
			}
			let outdir = args
				.get(ai + 2)
				.map(|arg| PathBuf::from(arg.as_os_str()))
				.unwrap_or_else(|| PathBuf::from("."));
			extract(&archive, &outdir, nthreads.max(1))
		}
		_ => usage(&argv0),
	};
	if let Err(e) = result {
		eprintln!("ffzip: {}", e);
		process::exit(1);
	}
}
