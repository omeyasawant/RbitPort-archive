//! `victory`: the command-line front end.
//!
//! Every command reads the user's own files and writes only to stdout or to
//! the user's cache directory (outside the repository).

mod census;
mod inspect;
mod run;
mod shader;
mod translate;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(
    name = "victory",
    version,
    about = "Run an Xbox Series title natively on Windows"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Summarise one PE image: headers, sections, imports, TLS, build id.
    Inspect {
        file: PathBuf,
        /// List every imported function.
        #[arg(long)]
        imports: bool,
        /// List every exported function.
        #[arg(long)]
        exports: bool,
    },
    /// Aggregate the imports of every PE image under the given paths and
    /// show which ones our runtime covers. Defaults to the configured
    /// game and test-title directories.
    Census {
        paths: Vec<PathBuf>,
        /// Do not count host pass-through as covered.
        #[arg(long)]
        strict: bool,
        /// List every missing `dll!function`, most used first.
        #[arg(long)]
        missing: bool,
    },
    /// List the `dll!export` pairs an import library describes.
    LibExports {
        lib: PathBuf,
        /// List every export, not just per-DLL counts.
        #[arg(long)]
        list: bool,
    },
    /// Find shader containers in files or directories (also inside engine
    /// archives, if uncompressed) and report their layout.
    ShaderInfo {
        paths: Vec<PathBuf>,
        /// Print one line per container found.
        #[arg(long)]
        verbose: bool,
        /// Also list the decoded native instructions (implies --verbose).
        #[arg(long)]
        disasm: bool,
    },
    /// Run every shader found (containers, SGD5 files) through the
    /// translator and report what it cannot handle yet.
    Translate {
        paths: Vec<PathBuf>,
        /// Check emitted DXIL with dxil.dll's validator (`VICTORY_DXIL`,
        /// else the newest Windows SDK's).
        #[arg(long)]
        validate: bool,
        /// Also create a host D3D12 pipeline for each emitted shader.
        #[arg(long)]
        pipelines: bool,
        /// Print one line per program and outcome.
        #[arg(long)]
        list: bool,
        /// Worker threads (default: every logical core).
        #[arg(long)]
        jobs: Option<usize>,
        /// Warm the run's shader cache: a file of shader hashes (the 16
        /// hex digits a run's log names a shader by, anywhere in a line);
        /// the containers with those hashes are translated into the
        /// cache and nothing else is done. Set `VICTORY_HOST_WAVE` and
        /// `VICTORY_VIEW_LIMIT` to what the run's log says of the host.
        #[arg(long)]
        warm: Option<PathBuf>,
    },
    /// Prepare, map and bind a title executable; with --execute, run it.
    Run {
        /// Executable to bind/run (legacy form: `victory run <exe>`).
        #[arg(value_name = "EXE", required_unless_present = "game_dir", conflicts_with = "game_dir")]
        exe: Option<PathBuf>,
        /// Game package directory containing game_scarlett_master.exe.
        #[arg(long, value_name = "DIR", required_unless_present = "exe")]
        game_dir: Option<PathBuf>,
        /// Apply the RbitPort-supported Windows/NVIDIA tuned profile.
        #[arg(long, value_enum, default_value_t = LaunchProfile::WindowsNvidia)]
        profile: LaunchProfile,
        /// Prefer fresh host windows and buffers for visual quality (trades frame rate).
        #[arg(long)]
        quality: bool,
        /// Write one FPS/frame-time/draw sample per second to the user's RbitPort cache.
        #[arg(long)]
        frametime_dump: bool,
        /// Translate shaders discovered in the game's top-level .rpf archives before launch.
        #[arg(long)]
        warm: bool,
        /// Translate shaders from shaders.rpf, the title executable and its shader DLLs.
        #[arg(long)]
        precompile: bool,
        /// Enable batched card-buffer rehashing.
        #[arg(long)]
        batch_card_rehash: bool,
        /// Hold the virtual controller's A button for up to 150 seconds.
        #[arg(long)]
        auto_a: bool,
        /// What unimplemented imports do when called.
        #[arg(long, value_enum, default_value_t = Unimplemented::Trap)]
        unimplemented: Unimplemented,
        /// Disable host pass-through (everything must be implemented by us).
        #[arg(long)]
        strict: bool,
        /// Actually start a title passed as a positional executable; --game-dir starts automatically.
        #[arg(long)]
        execute: bool,
        /// The console model the title sees (device type, memory).
        #[arg(long, value_enum, default_value_t = Console::SeriesX)]
        console: Console,
        /// Arguments for the title, after `--` (it reads the whole command
        /// line; a title that relaunches itself passes some).
        #[arg(last = true)]
        title_args: Vec<String>,
    },
    /// Show the resolved configuration and check it.
    Config,
}

#[derive(Clone, Copy, ValueEnum)]
enum Unimplemented {
    Trap,
    Zero,
}

#[derive(Clone, Copy, ValueEnum)]
enum Console {
    SeriesX,
    SeriesS,
}

#[derive(Clone, Copy, ValueEnum)]
enum LaunchProfile {
    WindowsNvidia,
    Defaults,
}

fn main() -> Result<()> {
    // The audio recorder `run` starts for `VICTORY_AUDIO_CAPTURE`.
    #[cfg(all(windows, feature = "diagnostics"))]
    if victory_hle::modules::audio::capture::child() {
        victory_core::logging::init("info");
        return Ok(());
    }
    let cli = Cli::parse();
    if let Command::Run {
        game_dir: Some(game_dir),
        profile,
        quality,
        frametime_dump,
        batch_card_rehash,
        auto_a,
        ..
    } = &cli.command
    {
        apply_launch_environment(
            game_dir,
            *profile,
            *quality,
            *frametime_dump,
            *batch_card_rehash,
            *auto_a,
        )?;
    }
    victory_core::logging::init("info");
    match cli.command {
        Command::Inspect {
            file,
            imports,
            exports,
        } => inspect::run(&file, imports, exports),
        Command::Census {
            paths,
            strict,
            missing,
        } => census::run(paths, strict, missing),
        Command::LibExports { lib, list } => inspect::lib_exports(&lib, list),
        Command::ShaderInfo {
            paths,
            verbose,
            disasm,
        } => shader::run(paths, verbose || disasm, disasm),
        Command::Translate {
            paths,
            validate,
            pipelines,
            list,
            jobs,
            warm,
        } => {
            // `VICTORY_VIEW_LIMIT=<null slot>`: translate as on a host whose view heap is capped
            if let Some(n) = std::env::var("VICTORY_VIEW_LIMIT").ok().and_then(|v| v.parse().ok()) {
                victory_shader::emit::set_view_heap_limit(n);
            }
            // `VICTORY_HOST_WAVE=32`: translate as for a GPU whose waves are at most 32 lanes
            if let Some(n) = std::env::var("VICTORY_HOST_WAVE").ok().and_then(|v| v.parse().ok()) {
                victory_shader::emit::set_host_max_wave(n);
            }
            if let Some(file) = warm {
                return translate::warm(paths, &file, jobs);
            }
            translate::run(paths, validate, pipelines, list, jobs)
        }
        Command::Run {
            exe,
            game_dir,
            unimplemented,
            strict,
            execute,
            console,
            profile: _,
            quality: _,
            frametime_dump: _,
            warm,
            precompile,
            batch_card_rehash: _,
            auto_a: _,
            title_args: _,
        } => {
            if let Some(game_dir) = game_dir {
                let exe = game_dir.join("game_scarlett_master.exe");
                anyhow::ensure!(exe.is_file(), "game executable not found: {}", exe.display());
                if warm {
                    let archives = std::fs::read_dir(&game_dir)?
                        .filter_map(std::result::Result::ok)
                        .map(|entry| entry.path())
                        .filter(|path| {
                            path.is_file()
                                && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("rpf"))
                        })
                        .collect::<Vec<_>>();
                    anyhow::ensure!(!archives.is_empty(), "no top-level .rpf archives found in {}", game_dir.display());
                    println!("Warming shader translations from {} game archives...", archives.len());
                    translate::warm(archives, std::path::Path::new("all"), None)?;
                }
                if precompile {
                    let inputs = [
                        game_dir.join("shaders.rpf"),
                        exe.clone(),
                        game_dir.join("XboxBvhBuilder.dll"),
                        game_dir.join("amd_fidelityfx_upscaler_xbox.dll"),
                    ];
                    for input in &inputs {
                        anyhow::ensure!(input.is_file(), "--precompile input is missing: {}", input.display());
                    }
                    println!("Pretranslating shader containers from the game executable, shaders.rpf and shader DLLs...");
                    translate::warm(inputs.into(), std::path::Path::new("all"), None)?;
                }
                run::run(&exe, unimplemented, strict, true, console)
            } else if let Some(exe) = exe {
                run::run(&exe, unimplemented, strict, execute, console)
            } else {
                anyhow::bail!("pass an executable or --game-dir")
            }
        }
        Command::Config => show_config(),
    }
}

fn apply_launch_environment(
    game_dir: &std::path::Path,
    profile: LaunchProfile,
    quality: bool,
    frametime_dump: bool,
    batch_card_rehash: bool,
    auto_a: bool,
) -> Result<()> {
    use std::ffi::OsString;

    let cfg = victory_core::Config::load()?;
    let mut settings: Vec<(String, OsString)> = vec![("VICTORY_GAME_DIR".into(), game_dir.as_os_str().to_owned())];
    if matches!(profile, LaunchProfile::WindowsNvidia) {
        settings.extend([
            ("VICTORY_TEXTURE_NO_WAIT", "1"),
            ("VICTORY_RELAY", "2"),
            ("VICTORY_WIDE_BACK", "1"),
            ("VICTORY_CARD_REHASH_RUNS", "1"),
            ("VICTORY_JOIN_COPIES", "1"),
            ("VICTORY_INDIRECT_WINDOW", "1"),
            ("VICTORY_D3D12_DRED", "light"),
            ("VICTORY_WAVE_WIDE_ONLY", "369cbe906ea72764,2cc4c197ee29e291"),
            ("VICTORY_CARD_BUFFERS_MIN_KB", "64"),
            ("VICTORY_CARD_BUFFERS_MB", "1536"),
            ("VICTORY_CARD_WINDOWS_MB", "1024"),
            ("VICTORY_CARD_RESERVE_BUDGETS", "1"),
            ("VICTORY_JOIN_PARTS", "8"),
            ("VICTORY_PIPELINE_WORKERS", "3"),
            ("VICTORY_SYNC_BESIDE", "1"),
            ("VICTORY_OVERLAY", "1"),
        ].into_iter().map(|(name, value)| (name.into(), value.into())));
    }
    if quality {
        settings.extend([
            ("VICTORY_CARD_WINDOWS_MB", "0"),
            ("VICTORY_CARD_BUFFERS_MB", "1024"),
            ("VICTORY_TEXTURE_STAGE_MB", "192"),
        ].into_iter().map(|(name, value)| (name.into(), value.into())));
    }
    if batch_card_rehash {
        settings.push(("VICTORY_CARD_REHASH_RUNS".into(), "1".into()));
    }
    if frametime_dump {
        settings.push(("VICTORY_FRAMETIME_DUMP".into(), "1".into()));
        settings.push(("VICTORY_FRAMETIME_DUMP_PATH".into(), cfg.cache_dir.join("frametime.csv").into_os_string()));
    }
    if auto_a {
        settings.push(("VICTORY_AUTO_A".into(), "150".into()));
    }
    // This runs immediately after CLI parsing, before logging, the GPU runtime,
    // or any worker threads are initialized.
    for (name, value) in settings {
        // SAFETY: main applies the complete environment before starting threads.
        unsafe { std::env::set_var(name, value) };
    }
    Ok(())
}

fn show_config() -> Result<()> {
    let cfg = victory_core::Config::load()?;
    let status = |p: &Option<PathBuf>| match p {
        Some(p) if p.exists() => format!("{}", p.display()),
        Some(p) => format!("{}  (does not exist)", p.display()),
        None => "(not set)".to_owned(),
    };
    println!(
        "config file : {}",
        cfg.source
            .as_ref()
            .map_or("(none)".into(), |p| p.display().to_string())
    );
    println!("game_dir    : {}", status(&cfg.game_dir));
    println!("cache_dir   : {}", cfg.cache_dir.display());
    println!("data_dir    : {}", cfg.data_dir.display());
    for t in &cfg.test_titles {
        println!("test_title  : {}", status(&Some(t.clone())));
    }
    for p in cfg
        .game_dir
        .iter()
        .chain(&cfg.test_titles)
        .chain([&cfg.cache_dir, &cfg.data_dir])
    {
        if let Err(e) = victory_core::ensure_outside_repo(p) {
            println!("POLICY VIOLATION: {e}");
        }
    }
    Ok(())
}

/// Paths given on the command line, or the configured game + test titles.
pub(crate) fn default_paths(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    if !paths.is_empty() {
        return Ok(paths);
    }
    let cfg = victory_core::Config::load()?;
    let all: Vec<PathBuf> = cfg.game_dir.into_iter().chain(cfg.test_titles).collect();
    anyhow::ensure!(
        !all.is_empty(),
        "no paths given and none configured (see victory.example.toml)"
    );
    Ok(all)
}
