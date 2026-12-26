use crate::model::{self,Res,wide,pathwide};
use serde::{Deserialize,Serialize};
use sha2::{Sha256,Digest};
use std::{fs,io::{Read,Cursor},path::{Path,PathBuf},process::Command,os::windows::process::CommandExt,time::Duration,thread};
use windows_sys::Win32::{Foundation::CloseHandle,Storage::FileSystem::{MoveFileExW,MOVEFILE_REPLACE_EXISTING,MOVEFILE_WRITE_THROUGH},System::Threading::{OpenProcess,WaitForSingleObject},UI::WindowsAndMessaging::{MessageBoxW,MB_OK,MB_ICONWARNING}};
const REPO:&str="https://github.com/TeePock/CursorFlux.git";
pub const VERSION:&str=env!("CARGO_PKG_VERSION");
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Release{pub version:String,pub tag:String,pub object:String}
#[derive(Clone,Debug,Serialize,Deserialize)]struct Plan{release:Release,archive_sha:String,exe_sha:String,icon_sha:String}
pub fn parse_version(s:&str)->Option<(u32,u32,u32)>{
 let s=s.strip_prefix('v').unwrap_or(s);let p=s.split('.').collect::<Vec<_>>();if p.len()!=3||p.iter().any(|x|x.is_empty()||x.len()>9||!x.bytes().all(|c|c.is_ascii_digit())){return None;}Some((p[0].parse().ok()?,p[1].parse().ok()?,p[2].parse().ok()?))
}
fn valid_hash(s:&str,len:usize)->bool{s.len()==len&&s.bytes().all(|c|c.is_ascii_hexdigit())}
fn hex(data:&[u8])->String{data.iter().map(|b|format!("{b:02x}")).collect()}
pub fn sha(bytes:&[u8])->String{hex(&Sha256::digest(bytes))}
fn git(dir:&Path,args:&[&str])->Res<Vec<u8>>{
 let git=std::env::var_os("ProgramFiles").map(PathBuf::from).unwrap_or_else(||PathBuf::from("C:\\Program Files")).join("Git/cmd/git.exe");
 let executable=if git.is_file(){git}else{PathBuf::from("git.exe")};
 let result=Command::new(executable).current_dir(dir).args(["-c","http.lowSpeedLimit=100","-c","http.lowSpeedTime=15"]).args(args).env("GIT_TERMINAL_PROMPT","0").env("GCM_INTERACTIVE","Never").creation_flags(0x08000000).output()
   .map_err(|e|format!("Git недоступен: {e}"))?;
 if !result.status.success(){let message=String::from_utf8_lossy(&result.stderr);let m=if message.contains("Authentication")||message.contains("could not read Username")||message.contains("Repository not found"){"Нет доступа к приватному GitHub. Проверь вход в Git Credential Manager."}else{"Не удалось соединиться с репозиторием. Проверь интернет/Git."};return Err(m.into());}
 Ok(result.stdout)
}
pub fn check(current:&str)->Res<Option<Release>>{
 let own=parse_version(current).ok_or("Некорректная локальная версия")?;
 let raw=git(&model::app_dir(),&["ls-remote","--tags","--refs",REPO])?;
 let mut best:Option<((u32,u32,u32),Release)>=None;
 for line in String::from_utf8_lossy(&raw).lines(){let Some((object,reference))=line.split_once('\t')else{continue};let Some(tag)=reference.strip_prefix("refs/tags/")else{continue};if !tag.starts_with('v')||!valid_hash(object,40){continue;}let Some(v)=parse_version(tag)else{continue};
  if v>own&&best.as_ref().is_none_or(|(prev,_)|v>*prev){best=Some((v,Release{version:tag[1..].into(),tag:tag.into(),object:object.into()}));}
 }
 Ok(best.map(|(_,r)|r))
}
fn archive_names(version:&str)->(String,String){let file=format!("Release/CursorFlux-{version}-rust-win-x64.zip");let checksum=format!("{file}.sha256");(file,checksum)}
fn unpack(data:&[u8])->Res<(Vec<u8>,Vec<u8>)>{
 if data.len()>32*1024*1024{return Err("Архив слишком большой".into());}
 let mut zip=zip::ZipArchive::new(Cursor::new(data))?;
 fn read(zip:&mut zip::ZipArchive<Cursor<&[u8]>>,name:&str,max:u64)->Res<Vec<u8>>{
  let f=zip.by_name(name)?;if f.size()>max||f.is_dir(){return Err("Размер файла обновления недопустим".into());}
  let mut out=Vec::new();f.take(max+1).read_to_end(&mut out)?;if out.len()as u64>max{return Err("Файл обновления слишком большой".into());}Ok(out)
 }
 let exe=read(&mut zip,"CursorFluxRust.exe",24*1024*1024)?;let icon=read(&mut zip,"CursorFlux.ico",1024*1024)?;
 if exe.len()<100_000||!exe.starts_with(b"MZ")||!icon.starts_with(&[0,0,1,0]){return Err("Формат сборки обновления некорректен".into());}Ok((exe,icon))
}
pub fn prepare(release:Release,current:&str)->Res<PathBuf>{
 if parse_version(&release.version).ok_or("Некорректная версия")?<=parse_version(current).ok_or("Некорректная текущая версия")?||release.tag!=format!("v{}",release.version)||!valid_hash(&release.object,40){return Err("Обновление не новее текущей версии".into());}
 let root=model::app_dir().join("Updates");fs::create_dir_all(&root)?;
 let stage=root.join(format!("{}-{}",release.tag,model::now_id()));fs::create_dir(&stage)?;
 let checkout=stage.join("repo");fs::create_dir(&checkout)?;
 git(&checkout,&["init","--quiet"])?;
 let reference=format!("refs/tags/{}:refs/tags/{}",release.tag,release.tag);
 git(&checkout,&["fetch","--quiet","--depth","1","--no-tags",REPO,&reference])?;
 let actual=git(&checkout,&["rev-parse",&format!("refs/tags/{}",release.tag)])?;
 if String::from_utf8_lossy(&actual).trim()!=release.object{return Err("Тег изменился после проверки. Проверь обновление снова.".into());}
 let (asset,checksum)=archive_names(&release.version);let spec=format!("{}:{asset}",release.tag);let sumspec=format!("{}:{checksum}",release.tag);
 let data=git(&checkout,&["show",&spec])?;let sums=git(&checkout,&["show",&sumspec])?;
 let expected=String::from_utf8_lossy(&sums).split_whitespace().next().unwrap_or("").to_ascii_lowercase();
 if !valid_hash(&expected,64)||sha(&data)!=expected{return Err("SHA-256 архива не совпал. Обновление отменено.".into());}
 let (exe,icon)=unpack(&data)?;
 fs::write(stage.join("archive.zip"),&data)?;fs::write(stage.join("new.exe"),&exe)?;fs::write(stage.join("new.ico"),&icon)?;
 let plan=Plan{release,archive_sha:expected,exe_sha:sha(&exe),icon_sha:sha(&icon)};model::atomic_json(&stage.join("update.json"),&plan)?;
 // Git checkout is a unique private staging directory created above; remove only that checked path.
 if let (Ok(c),Ok(s))=(checkout.canonicalize(),stage.canonicalize()){if c.parent()==Some(s.as_path())&&c.file_name().and_then(|n|n.to_str())==Some("repo"){let _=fs::remove_dir_all(c);}}
 Ok(stage)
}
fn verify_stage(stage:&Path)->Res<Plan>{
 let plan:Plan=serde_json::from_slice(&fs::read(stage.join("update.json"))?)?;
 if parse_version(&plan.release.version).is_none()||plan.release.tag!=format!("v{}",plan.release.version)||!valid_hash(&plan.release.object,40){return Err("Некорректный план обновления".into());}
 let archive=fs::read(stage.join("archive.zip"))?;if sha(&archive)!=plan.archive_sha{return Err("Архив обновления был изменён".into());}
 let (exe,ico)=unpack(&archive)?;
 if sha(&exe)!=plan.exe_sha||sha(&ico)!=plan.icon_sha||sha(&fs::read(stage.join("new.exe"))?)!=plan.exe_sha||sha(&fs::read(stage.join("new.ico"))?)!=plan.icon_sha{return Err("Файлы обновления повреждены".into());}
 Ok(plan)
}
pub fn verify_prepared(stage:&Path)->Res<String>{let p=verify_stage(stage)?;Ok(format!("Verified {} SHA-256 {}",p.release.version,p.archive_sha))}
pub fn launch_installer(stage:&Path)->Res<()>{
 let path=stage.canonicalize()?;let app=model::app_dir().canonicalize()?;
 if path.parent().and_then(Path::parent)!=Some(app.as_path())||path.parent().and_then(Path::file_name).and_then(|n|n.to_str())!=Some("Updates"){return Err("Недопустимая папка обновления".into());}
 let plan=verify_stage(&path)?;if parse_version(&plan.release.version)<=parse_version(VERSION){return Err("Отказ понижения версии".into());}
 let helper=path.join("CursorFluxUpdater.exe");fs::copy(std::env::current_exe()?,&helper)?;
 Command::new(helper).arg("--install-update").arg(std::process::id().to_string()).creation_flags(0x08000000).spawn()?;Ok(())
}
unsafe fn move_replace(src:&Path,dst:&Path)->Res<()>{unsafe{if MoveFileExW(pathwide(src).as_ptr(),pathwide(dst).as_ptr(),MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH)==0{return Err(std::io::Error::last_os_error().into());}}Ok(())}
pub fn install(pid:u32)->Res<()>{
 let stage=model::app_dir().canonicalize()?;let updates=stage.parent().ok_or("No updates folder")?;let root=updates.parent().ok_or("No application folder")?;
 if updates.file_name().and_then(|n|n.to_str())!=Some("Updates")||!root.join("CursorFluxRust.exe").is_file(){return Err("Недопустимая папка приложения".into());}
 let plan=verify_stage(&stage)?;if parse_version(&plan.release.version)<=parse_version(VERSION){return Err("Отказ понижения версии".into());}
 unsafe{let handle=OpenProcess(0x00100000,0,pid);if !handle.is_null(){let outcome=WaitForSingleObject(handle,20000);CloseHandle(handle);if outcome!=0{return Err("Приложение не завершилось; обновление отменено".into());}}}
 if root.join("cursor-backup.json").exists(){return Err("Курсоры ещё не восстановлены. Обновление не применено.".into());}
 let old=root.join("CursorFluxRust.exe");let icon=root.join("CursorFlux.ico");let backup=root.join("UpdateBackup").join(format!("v{}-{}",VERSION,model::now_id()));fs::create_dir_all(&backup)?;
 fs::copy(&old,backup.join("CursorFluxRust.exe"))?;if icon.exists(){fs::copy(&icon,backup.join("CursorFlux.ico"))?;}
 let result=(||->Res<()>{unsafe{move_replace(&stage.join("new.exe"),&old)?;move_replace(&stage.join("new.ico"),&icon)?;}
  let mut new=Command::new(&old).current_dir(root).spawn()?;thread::sleep(Duration::from_secs(2));if let Some(status)=new.try_wait()?{return Err(format!("Обновлённая версия завершилась: {status}").into());}
  fs::write(root.join("update-success.txt"),format!("Updated {} to {}",VERSION,plan.release.version))?;Ok(())})();
 if result.is_err(){let _=fs::copy(backup.join("CursorFluxRust.exe"),&old);if backup.join("CursorFlux.ico").is_file(){let _=fs::copy(backup.join("CursorFlux.ico"),&icon);}let _=Command::new(&old).current_dir(root).spawn();}result
}
pub fn error_message(e:&str){unsafe{MessageBoxW(std::ptr::null_mut(),wide(e).as_ptr(),wide("CursorFlux — обновление").as_ptr(),MB_OK|MB_ICONWARNING);}}
#[cfg(test)]mod tests{use super::*;#[test]fn versions(){assert!(parse_version("4.10.0")>parse_version("4.9.9"));assert!(parse_version("v4.1.0").is_some());assert!(parse_version("v4.1.0-rc").is_none());assert!(parse_version("v4.1.0/../").is_none());}#[test]fn hash(){assert_eq!(sha(b"abc"),"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");}}

