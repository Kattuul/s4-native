//! `fsr1probe` — offscreen FSR 1 prototype CLI (AP 4K-05).
//!
//! Diagnostic output is English only (debug output, cf. AGENTS.md). The tool never touches game
//! files: inputs are synthetic patterns or image dumps the caller provides.
//!
//! ```text
//! fsr1probe info
//! fsr1probe pattern <kind> <w> <h> <out.raw>
//! fsr1probe run <input> <output> --in-w W --in-h H --out-w W --out-h H [options]
//! ```
//!
//! `run` options: `--method easu|rcas|fsr1` (default fsr1), `--sharpness <stops>` (default 0.2),
//! `--device cpu|gpu|both` (default cpu), `--bench <n>` (repeat the pass n times and report
//! timings), `--csv <file>` (per-iteration timings with a device column:
//! `device,iteration,submit_ms,total_ms,rss_kb`), `--check` (compare CPU and GPU outputs).
//! `--device both` requires `--check` and vice versa: with `both` the outputs are compared in
//! memory and no output file is written, so running `both` without `--check` (or `--check`
//! without `both`) is a usage error (exit 2), never a silent success. `method rcas` keeps the
//! image size, so `--out-w`/`--out-h` must equal the input size for it.
//! The input is auto-detected: PPM (P6, the s3play frame-dump format) or raw RGBA8 (needs
//! `--in-w`/`--in-h`). The output is always raw RGBA8. Exit codes: 0 ok, 1 check failed or run
//! error, 2 usage error.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use fsr1probe::fsr1;
use fsr1probe::gpu::{self, Method};
use fsr1probe::patterns;
use fsr1probe::rawio::{self, Image};

const USAGE: &str = "usage:
  fsr1probe info
  fsr1probe pattern <kind> <w> <h> <out.raw>     kinds: scale pixelart text edges gradient
  fsr1probe run <input> <output> --in-w W --in-h H --out-w W --out-h H
      [--method easu|rcas|fsr1] [--sharpness <stops>] [--device cpu|gpu|both]
      [--bench <n>] [--csv <file>] [--check]";

#[derive(Debug)]
struct RunOptions {
    input: PathBuf,
    output: PathBuf,
    in_w: Option<u32>,
    in_h: Option<u32>,
    out_w: u32,
    out_h: u32,
    method: Method,
    sharpness: f32,
    device: String,
    bench: u32,
    csv: Option<PathBuf>,
    check: bool,
}

fn parse_run_args(args: &[String]) -> Result<RunOptions, String> {
    let mut o = RunOptions {
        input: PathBuf::new(),
        output: PathBuf::new(),
        in_w: None,
        in_h: None,
        out_w: 0,
        out_h: 0,
        method: Method::Fsr1,
        sharpness: 0.2,
        device: "cpu".into(),
        bench: 1,
        csv: None,
        check: false,
    };
    let mut positional = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let mut take = |name: &str| -> Result<String, String> {
            i += 1;
            args.get(i).cloned().ok_or_else(|| format!("option {name} needs a value"))
        };
        match a.as_str() {
            "--in-w" => o.in_w = Some(take("--in-w")?.parse().map_err(|_| "bad --in-w")?),
            "--in-h" => o.in_h = Some(take("--in-h")?.parse().map_err(|_| "bad --in-h")?),
            "--out-w" => o.out_w = take("--out-w")?.parse().map_err(|_| "bad --out-w")?,
            "--out-h" => o.out_h = take("--out-h")?.parse().map_err(|_| "bad --out-h")?,
            "--method" => o.method = Method::parse(&take("--method")?)?,
            "--sharpness" => o.sharpness = take("--sharpness")?.parse().map_err(|_| "bad --sharpness")?,
            "--device" => {
                let d = take("--device")?;
                if !matches!(d.as_str(), "cpu" | "gpu" | "both") {
                    return Err(format!("bad --device {d:?}, use cpu, gpu or both"));
                }
                o.device = d;
            }
            "--bench" => o.bench = take("--bench")?.parse().map_err(|_| "bad --bench")?,
            "--csv" => o.csv = Some(PathBuf::from(take("--csv")?)),
            "--check" => o.check = true,
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other => positional.push(other.to_string()),
        }
        i += 1;
    }
    if positional.len() != 2 {
        return Err("run needs <input> and <output>".into());
    }
    o.input = PathBuf::from(&positional[0]);
    o.output = PathBuf::from(&positional[1]);
    if o.out_w == 0 || o.out_h == 0 {
        return Err("run needs --out-w and --out-h".into());
    }
    if o.bench == 0 {
        return Err("--bench must be at least 1".into());
    }
    if o.device == "both" && !o.check {
        return Err("--device both requires --check: the CPU and GPU outputs are compared in memory and no output file is written, so 'both' without '--check' would be a silent success".into());
    }
    if o.check && o.device != "both" {
        return Err("--check requires --device both: it compares the CPU and GPU outputs".into());
    }
    Ok(o)
}

/// CSV header and row format for `--csv` (the device column distinguishes CPU and GPU rows,
/// which share iteration numbers).
pub const CSV_HEADER: &str = "device,iteration,submit_ms,total_ms,rss_kb";

pub fn csv_row(device: &str, iteration: u32, submit_ms: f64, total_ms: f64, rss_kb: u64) -> String {
    format!("{device},{iteration},{submit_ms:.3},{total_ms:.3},{rss_kb}")
}

fn median_mut(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

fn p95(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    s[(s.len() - 1) * 95 / 100]
}

fn stats(name: &str, v: &[f64]) {
    let mut s = v.to_vec();
    let med = median_mut(&mut s);
    println!("{name}: median={med:.3} p95={:.3} min={:.3} max={:.3} ms (n={})", p95(v), s[0], s[s.len() - 1], v.len());
}

/// CPU execution of one method; returns the RGBA8 output and the elapsed ms.
fn run_cpu(img: &Image, out_w: u32, out_h: u32, method: Method, sharpness: f32) -> (Vec<u8>, f64) {
    let t0 = Instant::now();
    let src = fsr1::u8_to_f32(&img.pixels);
    let mut buf = vec![0f32; (out_w * out_h * 4) as usize];
    match method {
        Method::Easu => {
            fsr1::easu(&src, img.w, img.h, &mut buf, out_w, out_h, &fsr1::easu_constants(img.w, img.h, out_w, out_h));
        }
        Method::Rcas => {
            // RCAS alone keeps the input size; the caller must pass out == in for this method.
            fsr1::rcas(&src, img.w, img.h, &mut buf, sharpness);
        }
        Method::Fsr1 => {
            let mut mid = vec![0f32; (out_w * out_h * 4) as usize];
            fsr1::easu(&src, img.w, img.h, &mut mid, out_w, out_h, &fsr1::easu_constants(img.w, img.h, out_w, out_h));
            fsr1::rcas(&mid, out_w, out_h, &mut buf, sharpness);
        }
    }
    let ms = (Instant::now() - t0).as_secs_f64() * 1000.0;
    (fsr1::f32_to_u8(&buf), ms)
}

fn cmd_info() -> Result<(), String> {
    let gpu = gpu::create()?;
    println!("adapters seen by wgpu:");
    for a in &gpu.all_adapters {
        println!(
            "  name={:?} vendor={:#06x} device={:#06x} type={} backend={} driver={:?} driver_info={:?}",
            a.name, a.vendor, a.device, a.device_type, a.backend, a.driver, a.driver_info
        );
    }
    println!(
        "selected: name={:?} backend={} driver={:?} driver_info={:?}",
        gpu.adapter.name, gpu.adapter.backend, gpu.adapter.driver, gpu.adapter.driver_info
    );
    println!("shader features exercised by the passes: compute pipelines, textureGather (EASU),");
    println!("textureLoad (RCAS), filtering clamp-to-edge sampler, write-only storage textures");
    println!("(rgba32float EASU intermediate, rgba8unorm RCAS output), uniform buffers, bitcast bit tricks.");
    Ok(())
}

fn cmd_pattern(args: &[String]) -> Result<(), String> {
    if args.len() != 4 {
        return Err("pattern needs <kind> <w> <h> <out.raw>".into());
    }
    let w: u32 = args[1].parse().map_err(|_| "bad width")?;
    let h: u32 = args[2].parse().map_err(|_| "bad height")?;
    let px = patterns::generate(&args[0], w, h)?;
    let img = Image::new(w, h, px)?;
    rawio::write_raw(&PathBuf::from(&args[3]), &img)?;
    println!("pattern {}: {}x{} -> {} ({} bytes)", args[0], w, h, args[3], img.pixels.len());
    Ok(())
}

/// Error kind of the `run` command: usage errors exit with code 2, runtime failures with code 1.
enum RunError {
    Usage(String),
    Failure(String),
}

fn cmd_run(args: &[String]) -> Result<u8, RunError> {
    let o = parse_run_args(args).map_err(RunError::Usage)?;
    run_with_options(&o).map_err(RunError::Failure)
}

fn run_with_options(o: &RunOptions) -> Result<u8, String> {
    let img = rawio::read_auto(&o.input, o.in_w, o.in_h)?;
    if o.method == Method::Rcas && (img.w != o.out_w || img.h != o.out_h) {
        return Err("method rcas keeps the image size: --out-w/--out-h must equal the input size".into());
    }
    println!("input: {} {}x{}", o.input.display(), img.w, img.h);
    println!("output: {} {}x{}", o.output.display(), o.out_w, o.out_h);
    println!("method: {} sharpness={} stops device={} bench={}", o.method.name(), o.sharpness, o.device, o.bench);

    let mut csv_rows: Vec<String> = Vec::new();
    let mut exit_code = 0u8;

    if o.device == "cpu" || o.device == "both" {
        let mut submit = Vec::new();
        let mut last_out = Vec::new();
        let mut rss_max = 0u64;
        for it in 0..o.bench {
            let (out, ms) = run_cpu(&img, o.out_w, o.out_h, o.method, o.sharpness);
            submit.push(ms);
            last_out = out;
            if let Some(rss) = rawio::rss_kb() {
                rss_max = rss_max.max(rss);
            }
            csv_rows.push(csv_row("cpu", it, ms, ms, rawio::rss_kb().unwrap_or(0)));
        }
        println!("device: cpu (single-threaded reference)");
        stats("cpu submit_ms=total_ms", &submit);
        println!("rss_kb_max: {rss_max}");
        if o.device == "cpu" {
            rawio::write_raw(&o.output, &Image::new(o.out_w, o.out_h, last_out)?)?;
            println!("wrote {}", o.output.display());
        } else if o.check {
            // Compared against the GPU output below; keep the CPU output in memory.
            CPU_OUT.with(|c| *c.borrow_mut() = Some(last_out));
        }
    }

    if o.device == "gpu" || o.device == "both" {
        let g = gpu::create()?;
        println!("device: gpu name={:?} backend={} driver={:?} driver_info={:?}", g.adapter.name, g.adapter.backend, g.adapter.driver, g.adapter.driver_info);
        for a in &g.all_adapters {
            println!("  adapter: name={:?} type={} backend={} driver={:?}", a.name, a.device_type, a.backend, a.driver);
        }
        let pipe = gpu::FsrGpu::new(&g, img.w, img.h, o.out_w, o.out_h, o.sharpness)?;
        pipe.upload(&img.pixels)?;
        let timings = pipe.bench(o.method, o.bench)?;
        let submit: Vec<f64> = timings.iter().map(|t| t.0).collect();
        let total: Vec<f64> = timings.iter().map(|t| t.1).collect();
        let rss_max = rawio::rss_kb().unwrap_or(0);
        for (it, (s, t)) in timings.iter().enumerate() {
            csv_rows.push(csv_row("gpu", it as u32, *s, *t, rawio::rss_kb().unwrap_or(0)));
        }
        stats("gpu submit_ms", &submit);
        stats("gpu total_ms (incl. GPU completion wait)", &total);
        println!("rss_kb_max: {rss_max}");
        let out = pipe.readback(o.method)?;
        if o.device == "gpu" {
            rawio::write_raw(&o.output, &Image::new(o.out_w, o.out_h, out)?)?;
            println!("wrote {}", o.output.display());
        } else if o.check {
            let cpu_out = CPU_OUT.with(|c| c.borrow_mut().take());
            if let Some(cpu_out) = cpu_out {
                let (max_diff, gt1, gt2) = gpu::compare_rgba8(&cpu_out, &out);
                println!("check cpu-vs-gpu: max_abs_diff={max_diff} pixels_diff_gt1={gt1} pixels_diff_gt2={gt2} (of {})", o.out_w * o.out_h);
                if max_diff > 2 {
                    println!("check FAILED: CPU and GPU outputs differ by more than 2 LSB");
                    exit_code = 1;
                } else {
                    println!("check ok: CPU and GPU outputs agree within 2 LSB");
                }
            }
        }
    }

    if let Some(csv) = &o.csv {
        let mut content = String::from(CSV_HEADER);
        content.push('\n');
        for row in &csv_rows {
            content.push_str(row);
            content.push('\n');
        }
        std::fs::write(csv, content).map_err(|e| format!("{}: {e}", csv.display()))?;
        println!("wrote {}", csv.display());
    }
    Ok(exit_code)
}

thread_local! {
    static CPU_OUT: std::cell::RefCell<Option<Vec<u8>>> = const { std::cell::RefCell::new(None) };
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let result = match args[0].as_str() {
        "info" => cmd_info().map(|_| 0u8),
        "pattern" => cmd_pattern(&args[1..]).map(|_| 0u8),
        "run" => match cmd_run(&args[1..]) {
            Ok(code) => Ok(code),
            Err(RunError::Usage(msg)) => {
                eprintln!("error: {msg}");
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
            Err(RunError::Failure(msg)) => Err(msg),
        },
        other => {
            eprintln!("unknown command {other:?}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn csv_has_a_device_column() {
        assert_eq!(CSV_HEADER, "device,iteration,submit_ms,total_ms,rss_kb");
        assert_eq!(csv_row("cpu", 0, 1.5, 1.5, 1024), "cpu,0,1.500,1.500,1024");
        assert_eq!(csv_row("gpu", 3, 0.25, 2.5, 2048), "gpu,3,0.250,2.500,2048");
        // CPU and GPU rows share iteration numbers; the device column keeps them distinct.
        assert_ne!(csv_row("cpu", 1, 1.0, 1.0, 0), csv_row("gpu", 1, 1.0, 1.0, 0));
    }

    #[test]
    fn device_both_requires_check_and_vice_versa() {
        let base = ["in.raw", "out.raw", "--in-w", "4", "--in-h", "4", "--out-w", "8", "--out-h", "8"];
        // --device both without --check: usage error, never a silent success without output file.
        let mut a = base.to_vec();
        a.extend_from_slice(&["--device", "both"]);
        let err = parse_run_args(&args(&a)).unwrap_err();
        assert!(err.contains("--check"), "unexpected error: {err}");
        // --check without --device both: usage error.
        let mut b = base.to_vec();
        b.extend_from_slice(&["--check"]);
        assert!(parse_run_args(&args(&b)).is_err());
        let mut c = base.to_vec();
        c.extend_from_slice(&["--device", "gpu", "--check"]);
        assert!(parse_run_args(&args(&c)).is_err());
        // --device both --check: ok.
        let mut d = base.to_vec();
        d.extend_from_slice(&["--device", "both", "--check"]);
        let o = parse_run_args(&args(&d)).unwrap();
        assert_eq!(o.device, "both");
        assert!(o.check);
        // Plain cpu run: ok.
        let o = parse_run_args(&args(&base)).unwrap();
        assert_eq!(o.device, "cpu");
        assert!(!o.check);
    }
}
