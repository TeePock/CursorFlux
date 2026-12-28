#![windows_subsystem = "windows"]
#![allow(dead_code)]
mod art;
mod classic;
mod language;
mod model;
mod motion;
mod overlay;
mod studio;
mod updater;
use model::{Pack, Res, Settings};
use std::sync::atomic::Ordering;
use std::{
    fs, thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::HiDpi::*;
fn tests() -> Res<String> {
    // Check the helper handshake without touching the live cursor.
    drop(model::ArrowGuard::start()?);
    let root = model::app_dir().join("TestCursors");
    let mut s = Settings::default();
    let p = Pack {
        id: None,
        preset: None,
        name: "ION".into(),
        kind: "test".into(),
        paths: Default::default(),
    };
    art::generate(&s, &p, &root.join("ION"))?;
    s.scheme = "ORBIT".into();
    art::generate(&s, &p, &root.join("ORBIT"))?;
    let e = overlay::Engine::start(overlay::Config::from(&s, true), true);
    let start = Instant::now();
    thread::sleep(Duration::from_millis(750));
    let blocked = start.elapsed();
    let ticks = e.stats.ticks.load(Ordering::Relaxed);
    let frames = e.stats.frames.load(Ordering::Relaxed);
    let errors = e.stats.errors.load(Ordering::Relaxed);
    let max = e.stats.max_gap_us.load(Ordering::Relaxed);
    drop(e);
    if ticks < 45 || frames < 30 || errors > 0 {
        return Err(format!("Overlay: {ticks} ticks {frames} frames {errors} errors").into());
    }
    s.scheme = "ION".into();
    let ion = overlay::Engine::start(overlay::Config::from(&s, true), true);
    thread::sleep(Duration::from_millis(750));
    let ion_frames = ion.stats.frames.load(Ordering::Relaxed);
    if ion_frames < 30 || ion.stats.errors.load(Ordering::Relaxed) > 0 {
        return Err("ION render failed".into());
    }
    drop(ion);
    if let Some(size) = std::env::var("CURSORFLUX_PREVIEW_SIZE")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .filter(|v| (12..=26).contains(v))
    {
        s.pointer_size = size;
    }
    let mut animated_frames = 0;
    for kind in motion::STYLES {
        s.scheme = kind.name().into();
        s.accent = (kind.accent() | 0xff000000) as i32;
        let dir = root.join(kind.name());
        fs::create_dir_all(&dir)?;
        let file = dir.join("Arrow.cur");
        fs::write(&file, art::cur("Arrow", &s, 0.))?;
        model::validate(&file)?;
        let engine = overlay::Engine::start(overlay::Config::from(&s, true), true);
        thread::sleep(Duration::from_millis(240));
        let count = engine.stats.frames.load(Ordering::Relaxed);
        if count < 4 || engine.stats.errors.load(Ordering::Relaxed) > 0 {
            return Err(format!("{} overlay failed", kind.name()).into());
        }
        animated_frames += count;
    }
    for kind in classic::ALL {
        let path = root.join(format!("{}.cur", kind.name()));
        fs::write(&path, art::cur("Arrow", &kind.settings(), 0.))?;
        model::validate(&path)?;
    }
    studio::preview_file(&model::app_dir().join("studio-preview.bmp"), s.pointer_size)?;
    let report = studio::test_monitor_and_scroll()?;
    fs::write(model::app_dir().join("monitor-scroll-test.txt"), report)?;
    Ok(format!(
        "PASS: 50/50 cursor files validated; 10 motion presets ({animated_frames} frames); UI thread blocked {:.0}ms, ION {ion_frames} frames, ORBIT {ticks} ticks {frames} frames, max interval {:.2}ms, errors {errors}; {} catalog entries; UI rendered.",
        blocked.as_secs_f64() * 1000.,
        max as f64 / 1000.,
        model::catalog().len()
    ))
}
fn live_test() -> Res<String> {
    let before = model::snapshot()?;
    let mut s = Settings::default();
    let p = model::catalog()[0].clone();
    let a = model::apply(&s, &p)?;
    let ion = model::snapshot()?;
    let orbit = Settings {
        scheme: "ORBIT".into(),
        ..s.clone()
    };
    let failed = model::apply_with(&orbit, &model::catalog()[1], || {
        Err("simulated settings failure".into())
    });
    if !failed.is_err_and(|e| e.to_string() == "simulated settings failure")
        || model::snapshot()? != ion
    {
        return Err("Failed ORBIT did not roll back to ION".into());
    }
    model::restore()?;
    if model::snapshot()? != before {
        return Err("ION restore mismatch".into());
    }
    s.scheme = "ORBIT".into();
    let p = model::catalog()[1].clone();
    let b = model::apply(&s, &p)?;
    model::restore()?;
    if model::snapshot()? != before {
        return Err("ORBIT restore mismatch".into());
    }
    // This mode runs only on the disposable Windows integration runner.
    for name in ["SALEM", "DART"] {
        let pack = model::catalog()
            .into_iter()
            .find(|p| p.name == name)
            .ok_or("Missing motion preset")?;
        s.scheme = pack.name.clone();
        s.pack_name = pack.name.clone();
        model::apply(&s, &pack)?;
        let saved = model::snapshot()?;
        let result = (|| -> Res<()> {
            let mut guard = model::ArrowGuard::start()?;
            if !overlay::native_arrow_visible()? {
                return Err("Native Arrow missing before overlay handoff".into());
            }
            guard.mask()?;
            if overlay::native_arrow_visible()? {
                return Err("Native Arrow still visible under overlay".into());
            }
            if name == "DART" {
                guard.test_disconnect()?;
            } else {
                guard.restore()?;
            }
            if !overlay::native_arrow_visible()? {
                return Err("Native Arrow did not return after overlay".into());
            }
            Ok(())
        })();
        let intact = model::snapshot()? == saved;
        model::restore()?;
        result?;
        if !intact || model::snapshot()? != before {
            return Err(format!("{name} arrow restore mismatch").into());
        }
    }
    let edge = classic::Classic::Edge.settings();
    let pack = model::catalog()
        .into_iter()
        .find(|p| p.name == edge.scheme)
        .ok_or("Missing EDGE preset")?;
    model::apply(&edge, &pack)?;
    let applied = model::snapshot();
    model::restore()?;
    if applied? == before || model::snapshot()? != before {
        return Err("Classic arrow apply or restore mismatch".into());
    }
    Ok(format!(
        "PASS: ION {a}/13, rollback to ION, ORBIT {b}/13, SALEM overlay handoff, DART broken-pipe recovery, EDGE, all 17 previous registry roles restored byte-for-byte."
    ))
}
fn benchmark() -> Res<()> {
    use windows_sys::Win32::System::Threading::{GR_GDIOBJECTS, GetGuiResources};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    fn usage() -> (u64, u32) {
        unsafe {
            let process = GetCurrentProcess();
            let [mut start, mut end, mut kernel, mut user] = std::mem::zeroed();
            GetProcessTimes(process, &mut start, &mut end, &mut kernel, &mut user);
            let ticks = |t: windows_sys::Win32::Foundation::FILETIME| {
                (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
            };
            (
                ticks(kernel) + ticks(user),
                GetGuiResources(process, GR_GDIOBJECTS),
            )
        }
    }
    let mut report = String::new();
    for mode in ["ION", "ORBIT", "OFF"] {
        let settings = Settings {
            scheme: mode.into(),
            trail_enabled: mode != "OFF",
            ..Settings::default()
        };
        let e = overlay::Engine::start(overlay::Config::from(&settings, true), true);
        thread::sleep(Duration::from_secs(1));
        e.stats.intervals.lock().unwrap().clear();
        let start = Instant::now();
        let (cpu, gdi) = usage();
        let count = e.stats.frames.load(Ordering::Relaxed);
        thread::sleep(Duration::from_secs(60));
        let (after, handles) = usage();
        let load = (after - cpu) as f64 / 100000. / start.elapsed().as_secs_f64();
        let mut samples = e.stats.intervals.lock().unwrap().clone();
        samples.sort_unstable();
        let percentile = |p: usize| {
            samples
                .get(samples.len() * p / 100)
                .copied()
                .unwrap_or_default()
        };
        report.push_str(&format!("{mode} 60s frames={} errors={} ticks={} p95_us={} p99_us={} cpu_one_core={load:.2}% GDI={gdi}->{handles}\n",e.stats.frames.load(Ordering::Relaxed)-count,e.stats.errors.load(Ordering::Relaxed),samples.len(),percentile(95),percentile(99)));
        fs::write(model::app_dir().join("benchmark.txt"), &report)?;
    }
    Ok(())
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--watch-arrow") {
        if model::watch_arrow().is_err() {
            std::process::exit(1);
        }
        return;
    }
    if !matches!(
        args.get(1).map(String::as_str),
        Some(
            "--benchmark"
                | "--quit"
                | "--self-test"
                | "--install-update"
                | "--test-update-download"
                | "--check-update"
        )
    ) {
        unsafe {
            use windows_sys::Win32::{
                Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
                System::Threading::CreateMutexW,
                UI::WindowsAndMessaging::*,
            };
            let handle = CreateMutexW(
                std::ptr::null(),
                0,
                model::wide(r"Local\CursorFluxStudioLock").as_ptr(),
            );
            if handle.is_null() {
                std::process::exit(1)
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                if args.iter().any(|v| v == "--restore" || v == "--test-live") {
                    std::process::exit(1)
                }
                let h = FindWindowW(
                    model::wide("CursorFluxNativeStudio").as_ptr(),
                    std::ptr::null(),
                );
                if !h.is_null() {
                    PostMessageW(h, WM_APP + 12, 0, 0);
                }
                return;
            }
        }
    }
    let result: Res<()> = if args.get(1).map(|a| a.as_str()) == Some("--install-update") {
        match args.get(2).and_then(|p| p.parse::<u32>().ok()) {
            Some(pid) => {
                let r = updater::install(pid);
                if let Err(e) = &r {
                    updater::error_message(&e.to_string());
                }
                r
            }
            None => Err("Invalid update pid".into()),
        }
    } else if args.get(1).map(|a| a.as_str()) == Some("--check-update") {
        let r = updater::check(args.get(2).map(|a| a.as_str()).unwrap_or(updater::VERSION));
        fs::write(model::app_dir().join("update-check.txt"), format!("{r:?}")).unwrap_or(());
        r.map(|_| ())
    } else if args.get(1).map(|a| a.as_str()) == Some("--test-update-download") {
        let r = (|| -> Res<String> {
            let current = args.get(2).map(|a| a.as_str()).unwrap_or(updater::VERSION);
            let rel = updater::check(current)?.ok_or("No newer version")?;
            let path = updater::prepare(rel, current)?;
            updater::verify_prepared(&path)
        })();
        fs::write(
            model::app_dir().join("update-download-test.txt"),
            format!("{r:?}"),
        )
        .unwrap_or(());
        r.map(|_| ())
    } else if args.get(1).is_some_and(|s| s == "--benchmark") {
        benchmark()
    } else if args.iter().any(|a| a == "--self-test") {
        let r = tests();
        let s = match &r {
            Ok(x) => x.clone(),
            Err(e) => format!("FAIL: {e}"),
        };
        let _ = fs::write(model::app_dir().join("self-test.txt"), s);
        r.map(|_| ())
    } else if args.iter().any(|a| a == "--test-live") {
        if model::backupfile().try_exists().unwrap_or(true) {
            std::process::exit(1);
        }
        let r = live_test();
        if r.is_err() {
            let _ = model::restore();
        }
        let s = match &r {
            Ok(x) => x.clone(),
            Err(e) => format!("FAIL: {e}"),
        };
        let _ = fs::write(model::app_dir().join("live-test.txt"), s);
        r.map(|_| ())
    } else if args.iter().any(|a| a == "--restore") {
        model::restore()
    } else if args.iter().any(|a| a == "--quit") {
        studio::quit();
        Ok(())
    } else {
        studio::run(args.iter().any(|a| a == "--background"))
    };
    if let Err(e) = result {
        let _ = fs::write(model::app_dir().join("error.txt"), e.to_string());
        std::process::exit(1);
    }
}
