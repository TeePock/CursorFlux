use crate::model::{self, Res, pathwide, wide};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Read},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW},
    System::Threading::{OpenProcess, WaitForSingleObject},
    UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW},
};
const REPO: &str = "https://github.com/TeePock/CursorFlux";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    pub tag: String,
    pub digest: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Plan {
    release: Release,
    archive_sha: String,
    exe_sha: String,
    icon_sha: String,
}
pub fn parse_version(s: &str) -> Option<(u32, u32, u32)> {
    let s = s.strip_prefix('v').unwrap_or(s);
    let p = s.split('.').collect::<Vec<_>>();
    if p.len() != 3
        || p.iter()
            .any(|x| x.is_empty() || x.len() > 9 || !x.bytes().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    Some((p[0].parse().ok()?, p[1].parse().ok()?, p[2].parse().ok()?))
}
fn valid_hash(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|c| c.is_ascii_hexdigit())
}
fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn sha(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}
fn download(url: &str, max: u64) -> Res<Vec<u8>> {
    use std::process::Stdio;
    let curl = PathBuf::from(std::env::var_os("SystemRoot").ok_or("SystemRoot")?)
        .join("System32/curl.exe");
    let mut child = Command::new(curl)
        .args([
            "-q",
            "--fail",
            "--silent",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-redirs",
            "5",
            "--connect-timeout",
            "10",
            "--max-time",
            "60",
            "--user-agent",
            "CursorFlux",
            url,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|e| format!("Недоступен системный curl.exe: {e}"))?;
    let mut bytes = Vec::new();
    let result = child
        .stdout
        .take()
        .ok_or("Нет потока загрузки")?
        .take(max + 1)
        .read_to_end(&mut bytes);
    if result.is_err() || bytes.len() as u64 > max {
        let _ = child.kill();
    }
    let status = child.wait()?;
    result?;
    if bytes.len() as u64 > max {
        return Err("Превышен размер файла".into());
    }
    if !status.success() {
        return Err(format!("GitHub недоступен. Код curl: {status}").into());
    }
    Ok(bytes)
}
fn parse_release(raw: &[u8], current: &str) -> Res<Option<Release>> {
    let meta: serde_json::Value = serde_json::from_slice(raw)?;
    if meta["draft"] == true || meta["prerelease"] == true {
        return Ok(None);
    }
    let tag = meta["tag_name"].as_str().ok_or("Нет тега")?;
    let version = tag.strip_prefix('v').ok_or("Нет версии")?;
    if parse_version(version).ok_or("Ошибка версии")?
        <= parse_version(current).ok_or("Ошибка локальной версии")?
    {
        return Ok(None);
    }
    let name = format!("CursorFlux-{version}-rust-win-x64.zip");
    let asset = meta["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|f| f["name"] == name))
        .ok_or("Сборка x64 не опубликована")?;
    let digest = asset["digest"]
        .as_str()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| valid_hash(s, 64))
        .ok_or("Нет SHA-256")?;
    Ok(Some(Release {
        version: version.into(),
        tag: tag.into(),
        digest: digest.into(),
    }))
}
pub fn check(current: &str) -> Res<Option<Release>> {
    parse_release(
        &download(
            "https://api.github.com/repos/TeePock/CursorFlux/releases/latest",
            1024 * 1024,
        )?,
        current,
    )
}
fn unpack(data: &[u8]) -> Res<(Vec<u8>, Vec<u8>)> {
    if data.len() > 32 * 1024 * 1024 {
        return Err("Архив слишком большой".into());
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(data))?;
    fn read(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str, max: u64) -> Res<Vec<u8>> {
        let f = zip.by_name(name)?;
        if f.size() > max || f.is_dir() {
            return Err("Размер файла обновления недопустим".into());
        }
        let mut out = Vec::new();
        f.take(max + 1).read_to_end(&mut out)?;
        if out.len() as u64 > max {
            return Err("Файл обновления слишком большой".into());
        }
        Ok(out)
    }
    let exe = read(&mut zip, "CursorFluxRust.exe", 24 * 1024 * 1024)?;
    let icon = read(&mut zip, "CursorFlux.ico", 1024 * 1024)?;
    if exe.len() < 100_000 || !exe.starts_with(b"MZ") || !icon.starts_with(&[0, 0, 1, 0]) {
        return Err("Формат сборки обновления некорректен".into());
    }
    Ok((exe, icon))
}
pub fn prepare(release: Release, current: &str) -> Res<PathBuf> {
    if parse_version(&release.version).ok_or("Некорректная версия")?
        <= parse_version(current).ok_or("Некорректная текущая версия")?
        || release.tag != format!("v{}", release.version)
        || !valid_hash(&release.digest, 64)
    {
        return Err("Обновление не новее текущей версии".into());
    }
    let root = model::app_dir().join("Updates");
    fs::create_dir_all(&root)?;
    let stage = root.join(format!("{}-{}", release.tag, model::now_id()));
    fs::create_dir(&stage)?;
    let data = download(
        &format!(
            "{REPO}/releases/download/{}/CursorFlux-{}-rust-win-x64.zip",
            release.tag, release.version
        ),
        32 * 1024 * 1024,
    )?;
    let expected = release.digest.clone();
    if sha(&data) != expected {
        return Err("SHA-256 архива не совпал".into());
    }
    let (exe, icon) = unpack(&data)?;
    fs::write(stage.join("archive.zip"), &data)?;
    fs::write(stage.join("new.exe"), &exe)?;
    fs::write(stage.join("new.ico"), &icon)?;
    let plan = Plan {
        release,
        archive_sha: expected,
        exe_sha: sha(&exe),
        icon_sha: sha(&icon),
    };
    model::atomic_json(&stage.join("update.json"), &plan)?;
    Ok(stage)
}
fn verify_stage(stage: &Path) -> Res<Plan> {
    let plan: Plan = serde_json::from_slice(&fs::read(stage.join("update.json"))?)?;
    if parse_version(&plan.release.version).is_none()
        || plan.release.tag != format!("v{}", plan.release.version)
        || !valid_hash(&plan.release.digest, 64)
    {
        return Err("Некорректный план обновления".into());
    }
    let archive = fs::read(stage.join("archive.zip"))?;
    if plan.release.digest != plan.archive_sha || sha(&archive) != plan.archive_sha {
        return Err("Архив обновления был изменён".into());
    }
    let (exe, ico) = unpack(&archive)?;
    if sha(&exe) != plan.exe_sha
        || sha(&ico) != plan.icon_sha
        || sha(&fs::read(stage.join("new.exe"))?) != plan.exe_sha
        || sha(&fs::read(stage.join("new.ico"))?) != plan.icon_sha
    {
        return Err("Файлы обновления повреждены".into());
    }
    Ok(plan)
}
pub fn verify_prepared(stage: &Path) -> Res<String> {
    let p = verify_stage(stage)?;
    Ok(format!(
        "Verified {} SHA-256 {}",
        p.release.version, p.archive_sha
    ))
}
pub fn launch_installer(stage: &Path, background: bool) -> Res<()> {
    let path = stage.canonicalize()?;
    let app = model::app_dir().canonicalize()?;
    if path.parent().and_then(Path::parent) != Some(app.as_path())
        || path
            .parent()
            .and_then(Path::file_name)
            .and_then(|n| n.to_str())
            != Some("Updates")
    {
        return Err("Недопустимая папка обновления".into());
    }
    let plan = verify_stage(&path)?;
    if parse_version(&plan.release.version) <= parse_version(VERSION) {
        return Err("Отказ понижения версии".into());
    }
    let helper = path.join("CursorFluxUpdater.exe");
    fs::copy(std::env::current_exe()?, &helper)?;
    Command::new(helper)
        .arg("--install-update")
        .arg(std::process::id().to_string())
        .args(background.then_some("--background"))
        .creation_flags(0x08000000)
        .spawn()?;
    Ok(())
}
unsafe fn move_replace(src: &Path, dst: &Path) -> Res<()> {
    unsafe {
        if MoveFileExW(
            pathwide(src).as_ptr(),
            pathwide(dst).as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        ) == 0
        {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    Ok(())
}
pub fn install(pid: u32) -> Res<()> {
    let stage = model::app_dir().canonicalize()?;
    let updates = stage.parent().ok_or("No updates folder")?;
    let root = updates.parent().ok_or("No application folder")?;
    if updates.file_name().and_then(|n| n.to_str()) != Some("Updates")
        || !root.join("CursorFluxRust.exe").is_file()
    {
        return Err("Недопустимая папка приложения".into());
    }
    let plan = verify_stage(&stage)?;
    if parse_version(&plan.release.version) <= parse_version(VERSION) {
        return Err("Отказ понижения версии".into());
    }
    unsafe {
        let handle = OpenProcess(0x00100000, 0, pid);
        if !handle.is_null() {
            let outcome = WaitForSingleObject(handle, 20000);
            CloseHandle(handle);
            if outcome != 0 {
                return Err("Приложение не завершилось; обновление отменено".into());
            }
        }
    }
    if model::storage_for(root)
        .join("cursor-backup.json")
        .try_exists()?
    {
        return Err("Курсоры ещё не восстановлены. Обновление не применено.".into());
    }
    let verified = verify_stage(&stage)?;
    if verified.archive_sha != plan.archive_sha {
        return Err("Обновление изменилось во время ожидания".into());
    }
    replace_and_verify(
        root,
        &stage,
        |old| {
            let mut new = Command::new(&old)
                .arg("--updated")
                .args(
                    std::env::args()
                        .any(|a| a == "--background")
                        .then_some("--background"),
                )
                .current_dir(root)
                .spawn()?;
            let ready = root.join(format!("ready-{}.txt", new.id()));
            let started = std::time::Instant::now();
            loop {
                if let Some(status) = new.try_wait()? {
                    return Err(format!("Ошибка запуска: {status}").into());
                }
                if fs::read_to_string(&ready).ok().as_deref() == Some(&plan.release.version) {
                    let _ = fs::remove_file(ready);
                    break;
                }
                if started.elapsed() > Duration::from_secs(30) {
                    new.kill()?;
                    new.wait()?;
                    return Err("Нет подтверждения запуска".into());
                }
                thread::sleep(Duration::from_millis(100));
            }
            thread::sleep(Duration::from_secs(2));
            if let Some(status) = new.try_wait()? {
                return Err(format!("Обновлённая версия завершилась: {status}").into());
            }
            let _ = fs::write(
                root.join("update-success.txt"),
                format!("Updated {} to {}", VERSION, plan.release.version),
            );
            Ok(())
        },
        |old| {
            Command::new(old)
                .arg("--rollback")
                .current_dir(root)
                .spawn()?;
            Ok(())
        },
    )
}
fn replace_and_verify(
    root: &Path,
    stage: &Path,
    start: impl FnOnce(&Path) -> Res<()>,
    restart: impl FnOnce(&Path) -> Res<()>,
) -> Res<()> {
    let old = root.join("CursorFluxRust.exe");
    let icon = root.join("CursorFlux.ico");
    let backup = root
        .join("UpdateBackup")
        .join(format!("v{}-{}", VERSION, model::now_id()));
    fs::create_dir_all(&backup)?;
    fs::copy(&old, backup.join("CursorFluxRust.exe"))?;
    for file in [
        "CursorFlux.ico",
        "settings.json",
        "motion-profiles.json",
        "Packs/index.json",
    ] {
        if root.join(file).try_exists()? {
            let target = backup.join(file);
            fs::create_dir_all(target.parent().unwrap())?;
            fs::copy(root.join(file), target)?;
        }
    }
    let result = (|| -> Res<()> {
        unsafe {
            move_replace(&stage.join("new.exe"), &old)?;
            move_replace(&stage.join("new.ico"), &icon)?;
        }
        start(&old)
    })();
    if result.is_err() {
        for file in [
            "CursorFluxRust.exe",
            "CursorFlux.ico",
            "settings.json",
            "motion-profiles.json",
            "Packs/index.json",
        ] {
            let source = backup.join(file);
            let destination = root.join(file);
            if source.try_exists()? {
                let temp = stage.join("rollback.tmp");
                fs::copy(source, &temp)?;
                unsafe {
                    move_replace(&temp, &destination)?;
                }
            } else if file == "CursorFlux.ico" && destination.try_exists()? {
                fs::remove_file(destination)?;
            }
        }
        restart(&old)?;
    }
    result
}
pub fn error_message(e: &str) {
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide(e).as_ptr(),
            wide("CursorFlux").as_ptr(),
            MB_OK | MB_ICONWARNING,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignore_unpublished_and_preview_builds() {
        for key in ["draft", "prerelease"] {
            let raw = serde_json::json!({(key):true,"tag_name":"v9.0.0"});
            assert!(
                parse_release(raw.to_string().as_bytes(), VERSION)
                    .unwrap()
                    .is_none()
            );
        }
    }
    #[test]
    fn auto_install_needs_explicit_consent() {
        let mut s: model::Settings = serde_json::from_str("{}").unwrap();
        assert!(!s.auto_update);
        s.auto_update = true;
        assert!(
            serde_json::from_slice::<model::Settings>(&serde_json::to_vec(&s).unwrap())
                .unwrap()
                .auto_update
        );
    }
    #[test]
    fn versions() {
        assert!(parse_version("4.10.0") > parse_version("4.9.9"));
        assert!(parse_version("v4.1.0").is_some());
        assert!(parse_version("v4.1.0-rc").is_none());
        assert!(parse_version("v4.1.0/../").is_none());
    }
    #[test]
    fn hash() {
        assert_eq!(
            sha(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

#[test]
fn failed_launch_restores_binary_icon_and_preferences() {
    let root = model::app_dir().join(format!("update-test-{}", model::now_id()));
    let stage = root.join("Updates/stage");
    fs::create_dir_all(&stage).unwrap();
    let files = [
        "CursorFluxRust.exe",
        "CursorFlux.ico",
        "settings.json",
        "motion-profiles.json",
    ];
    for name in files {
        fs::write(root.join(name), b"original").unwrap()
    }
    fs::write(stage.join("new.exe"), b"new").unwrap();
    fs::write(stage.join("new.ico"), b"icon").unwrap();
    let mut restarted = false;
    let result = replace_and_verify(
        &root,
        &stage,
        |exe| {
            assert_eq!(fs::read(exe)?, b"new");
            fs::write(root.join("settings.json"), b"changed")?;
            Err("no ready signal".into())
        },
        |exe| {
            assert_eq!(fs::read(exe)?, b"original");
            restarted = true;
            Ok(())
        },
    );
    assert!(result.is_err() && restarted);
    for name in files {
        assert_eq!(fs::read(root.join(name)).unwrap(), b"original")
    }
    fs::remove_dir_all(root).unwrap();
}
