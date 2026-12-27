use serde::{Deserialize,Serialize};
use std::{collections::BTreeMap,fs,path::{Path,PathBuf},io::{self,Write},time::{SystemTime,UNIX_EPOCH}};
use windows_sys::Win32::UI::WindowsAndMessaging::{LoadCursorFromFileW,DestroyCursor,SetSystemCursor,SystemParametersInfoW,SPI_SETCURSORS};
use winreg::{RegKey,RegValue,enums::*};
pub type Res<T> = Result<T,Box<dyn std::error::Error+Send+Sync>>;
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
pub fn pathwide(p:&Path)->Vec<u16>{use std::os::windows::ffi::OsStrExt;p.as_os_str().encode_wide().chain(Some(0)).collect()}
pub fn app_dir()->PathBuf{std::env::current_exe().unwrap().parent().unwrap().to_owned()}
pub fn legacy_dir()->PathBuf{std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join("CursorFlux").join("App")}
pub fn now_id()->String{format!("{}-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis(),std::process::id())}
pub fn atomic_json<T:Serialize>(path:&Path,val:&T)->Res<()>{
    let tmp=path.with_extension("tmp");
    let mut f=fs::File::create(&tmp)?;
    serde_json::to_writer_pretty(&mut f,val)?;f.sync_all()?;drop(f);
    if path.exists(){unsafe{use windows_sys::Win32::Storage::FileSystem::{MoveFileExW,MOVEFILE_REPLACE_EXISTING,MOVEFILE_WRITE_THROUGH};if MoveFileExW(pathwide(&tmp).as_ptr(),pathwide(path).as_ptr(),MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH)==0{return Err(io::Error::last_os_error().into());}}}
    else{fs::rename(tmp,path)?;}Ok(())
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(default,rename_all="PascalCase")]
pub struct Settings {
    pub accent:i32,pub trail_milliseconds:u32,pub trail_width:f32,pub pointer_size:u32,pub smoothness:u32,
    pub scheme:String,pub shape:String,pub pack_name:String,pub trail_enabled:bool,pub enabled:bool,pub suspend_fullscreen:bool,pub overrides:BTreeMap<String,String>,
    pub orbit_response:u32,pub click_pulse:bool,pub pulse_strength:f32,pub keep_default:bool,pub ui_scale:u32,
}
impl Default for Settings {
    fn default()->Self{Self{accent:0xff2ed8cb_u32 as i32,trail_milliseconds:170,trail_width:2.4,pointer_size:17,smoothness:3,scheme:"ION".into(),shape:"Dart".into(),pack_name:"ION".into(),trail_enabled:true,enabled:true,suspend_fullscreen:true,overrides:BTreeMap::new(),orbit_response:26,click_pulse:true,pulse_strength:4.5,keep_default:false,ui_scale:0}}
}
impl Settings{
    pub fn load()->Self{let p=app_dir().join("settings.json");let legacy=legacy_dir().join("settings.json");
        let p=if p.is_file(){p}else{legacy};
        let mut s=fs::read(p).ok().and_then(|b|serde_json::from_slice::<Self>(&b).ok()).unwrap_or_default();
        s.pointer_size=s.pointer_size.clamp(12,26);s.trail_milliseconds=s.trail_milliseconds.clamp(70,330);s.trail_width=s.trail_width.clamp(1.2,5.0);s.smoothness=s.smoothness.clamp(1,4);s.orbit_response=s.orbit_response.clamp(12,65);s.pulse_strength=s.pulse_strength.clamp(1.0,8.0);if ![0,100,125,150,175,200].contains(&s.ui_scale){s.ui_scale=0;}s
    }
    pub fn save(&self)->Res<()>{atomic_json(&app_dir().join("settings.json"),self)}
    pub fn rgb(&self)->[u8;3]{let k=self.accent as u32;[(k>>16) as u8,(k>>8) as u8,k as u8]}
    pub fn style(&self,key:&str)->&str{self.overrides.get(key).map(|s|s.as_str()).unwrap_or(&self.shape)}
}
#[derive(Clone,Copy,Debug)]pub struct Role{pub key:&'static str,pub label:&'static str,pub hint:&'static str,pub id:usize}
pub const ROLES:[Role;17]=[
 Role{key:"Arrow",label:"Указатель",hint:"Стандартный выбор",id:32512},Role{key:"Hand",label:"Ссылка",hint:"Интерактивная ссылка",id:32649},
 Role{key:"IBeam",label:"Текст",hint:"Редактирование текста",id:32513},Role{key:"Wait",label:"Загрузка",hint:"Ожидание",id:32514},
 Role{key:"AppStarting",label:"Фон",hint:"Приложение запускается",id:32650},Role{key:"Crosshair",label:"Точность",hint:"Перекрестие",id:32515},
 Role{key:"SizeWE",label:"Ширина",hint:"Горизонтальный размер",id:32644},Role{key:"SizeNS",label:"Высота",hint:"Вертикальный размер",id:32645},
 Role{key:"SizeNWSE",label:"Диаг. ↘",hint:"Диагональное изменение",id:32642},Role{key:"SizeNESW",label:"Диаг. ↗",hint:"Диагональное изменение",id:32643},
 Role{key:"SizeAll",label:"Сдвиг",hint:"Четыре направления",id:32646},Role{key:"No",label:"Запрет",hint:"Недоступное действие",id:32648},
 Role{key:"UpArrow",label:"Альтерн.",hint:"Альтернативный выбор",id:32516},Role{key:"Help",label:"Справка",hint:"Помощь",id:32651},
 Role{key:"NWPen",label:"Перо",hint:"Рукописный ввод",id:32631},Role{key:"Pin",label:"Метка",hint:"Выбор места",id:32671},Role{key:"Person",label:"Контакт",hint:"Выбор человека",id:32672}
];
pub const STYLES:[&str;4]=["Dart","Outline","Compact","Diamond"];
#[derive(Clone,Debug,Serialize,Deserialize)]#[serde(rename_all="PascalCase")]pub struct Pack{pub name:String,pub kind:String,pub paths:BTreeMap<String,PathBuf>}
fn stock(suffix:&str)->BTreeMap<String,PathBuf>{
    let base=PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into())).join("Cursors");
    [("Arrow","aero_arrow"),("Help","aero_helpsel"),("AppStarting","aero_working"),("Wait","aero_busy"),("Crosshair","cross_r"),("IBeam","beam_r"),("NWPen","aero_pen"),("No","aero_unavail"),("SizeNS","aero_ns"),("SizeWE","aero_ew"),("SizeNWSE","aero_nwse"),("SizeNESW","aero_nesw"),("SizeAll","aero_move"),("UpArrow","aero_up"),("Hand","aero_link"),("Pin","aero_pin"),("Person","aero_person")].iter()
        .map(|(r,n)|{let ext=if matches!(*r,"AppStarting"|"Wait"){"ani"}else{"cur"};let suf=if n.starts_with("aero_"){suffix}else{""};(r.to_string(),base.join(format!("{n}{suf}.{ext}")))}).collect()
}
const ORDER:[&str;17]=["Arrow","Help","AppStarting","Wait","Crosshair","IBeam","NWPen","No","SizeNS","SizeWE","SizeNWSE","SizeNESW","SizeAll","UpArrow","Hand","Pin","Person"];
pub fn is_cursor(p:&Path)->bool{p.extension().and_then(|s|s.to_str()).map(|e|e.eq_ignore_ascii_case("cur")||e.eq_ignore_ascii_case("ani")).unwrap_or(false)}
fn expand(s:&str)->PathBuf{
    let mut text=s.trim().trim_matches('"').to_owned();
    for _ in 0..8{let Some(i)=text.find('%')else{break};let Some(n)=text[i+1..].find('%')else{break};let j=i+1+n;
        let Ok(value)=std::env::var(&text[i+1..j])else{break};text.replace_range(i..=j,&value);}
    PathBuf::from(text)
}
fn imports(root:&Path)->Vec<Pack>{fs::read(root.join("Packs/index.json")).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default()}
pub fn catalog()->Vec<Pack>{
    let mut packs=vec![Pack{name:"ION".into(),kind:"НОВЫЙ".into(),paths:BTreeMap::new()},Pack{name:"ORBIT".into(),kind:"НОВЫЙ".into(),paths:BTreeMap::new()}];
    for (s,n) in [("","Windows — стандарт"),("_l","Windows — крупный"),("_xl","Windows — очень крупный")]{packs.push(Pack{name:n.into(),kind:"WINDOWS".into(),paths:stock(s)});}
    for (h,path) in [(HKEY_CURRENT_USER,r"Control Panel\Cursors\Schemes"),(HKEY_LOCAL_MACHINE,r"SOFTWARE\Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes"),(HKEY_LOCAL_MACHINE,r"Control Panel\Cursors\Schemes")]{
        if let Ok(k)=RegKey::predef(h).open_subkey(path){for (name,_) in k.enum_values().flatten(){if packs.iter().any(|p|p.name==name){continue;}if let Ok(v)=k.get_value::<String,_>(&name){let mut m=stock("");for (i,f) in v.split(',').take(17).enumerate(){let f=expand(f);if is_cursor(&f)&&f.exists(){m.insert(ORDER[i].into(),f);}}packs.push(Pack{name,kind:"СХЕМА".into(),paths:m});}}}
    }
    if let Ok(k)=RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Control Panel\Cursors"){let mut m=stock("");for r in ROLES{if let Ok(v)=k.get_value::<String,_>(r.key){let p=expand(&v);if is_cursor(&p)&&p.exists()&&!p.starts_with(app_dir().join("Cursors"))&&!p.starts_with(legacy_dir().join("Cursors")){m.insert(r.key.into(),p);}}}packs.push(Pack{name:"Текущая схема Windows".into(),kind:"ТЕКУЩАЯ".into(),paths:m});}
    for p in imports(&legacy_dir()).into_iter().chain(imports(&app_dir())){if !packs.iter().any(|q|q.name==p.name){packs.push(p);}}
    packs
}
pub fn validate(path:&Path)->Res<()>{
    let n=fs::metadata(path)?.len();if !is_cursor(path)||n>12*1024*1024{return Err("Ожидается .cur/.ani размером до 12 МБ".into());}
    unsafe{let h=LoadCursorFromFileW(pathwide(path).as_ptr());if h.is_null(){return Err(format!("Windows отклонила {}",path.display()).into());}DestroyCursor(h);}
    Ok(())
}
fn canonical(name:&str)->Option<&'static str>{
    let n:String=Path::new(name).file_stem()?.to_string_lossy().to_lowercase().chars().filter(|c|c.is_ascii_alphanumeric()).collect();
    let rules:[(&str,&[&str]);17]=[("AppStarting",&["appstarting","working","background"]),("SizeNWSE",&["nwse","diagonal1","size1"]),("SizeNESW",&["nesw","diagonal2","size2"]),("SizeWE",&["sizewe","horizontal","ew","size3"]),("SizeNS",&["sizens","vertical","ns","size4"]),("SizeAll",&["sizeall","move","allmove"]),("Crosshair",&["crosshair","cross","precision"]),("IBeam",&["ibeam","beam","text"]),("Hand",&["hand","link","pointing"]),("Wait",&["busy","wait","loading"]),("No",&["unavail","nodrop","forbidden","no"]),("Help",&["help","question"]),("NWPen",&["pen","handwriting"]),("UpArrow",&["uparrow","alternate","up"]),("Pin",&["pin","location"]),("Person",&["person","contact"]),("Arrow",&["arrow","normal","pointer","default"])];
    for (key,tokens) in rules{if tokens.iter().any(|t|n==*t||n.ends_with(t)||n.starts_with(t)){return Some(key)}}None
}
pub fn import(path:&Path,role:&str,merge:Option<&Pack>)->Res<Pack>{
    let root=app_dir().join("Packs");fs::create_dir_all(&root)?;let dir=root.join(now_id());fs::create_dir(&dir)?;
    let mut map=merge.map(|p|p.paths.clone()).unwrap_or_default();let mut added=0;
    let mut add=|file:&Path,r:&str|->Res<()> {validate(file)?;let dest=dir.join(format!("{r}.{}",file.extension().unwrap().to_string_lossy().to_lowercase()));fs::copy(file,&dest)?;map.insert(r.to_string(),dest);added+=1;Ok(())};
    if path.is_dir(){for f in fs::read_dir(path)?.flatten().map(|e|e.path()).filter(|p|p.is_file()&&is_cursor(p)).take(100){if let Some(role)=canonical(&f.file_name().unwrap().to_string_lossy()){add(&f,role)?;}}}
    else if path.extension().and_then(|s|s.to_str()).map(|s|s.eq_ignore_ascii_case("zip")).unwrap_or(false){
        let mut zip=zip::ZipArchive::new(fs::File::open(path)?)?;let mut total=0u64;
        for i in 0..zip.len().min(1000){let mut entry=zip.by_index(i)?;let name=entry.name().to_owned();if !is_cursor(Path::new(&name)){continue;}let Some(role)=canonical(&name)else{continue};if entry.size()>12*1024*1024||total+entry.size()>80*1024*1024{return Err("Слишком большой архив".into());}total+=entry.size();let tmp=dir.join(format!("tmp-{i}.{}",Path::new(&name).extension().unwrap().to_string_lossy()));let mut out=fs::File::create(&tmp)?;io::copy(&mut entry,&mut out)?;out.flush()?;drop(out);add(&tmp,role)?;let _=fs::remove_file(tmp);}
    }else{add(path,role)?;}
    if added==0{return Err("Роли файлов не распознаны. Выбери отдельный файл и нужное состояние.".into());}
    let mut list=imports(&app_dir());let original=path.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let mut name=merge.map(|p|if p.kind=="ИМПОРТ"{p.name.clone()}else{format!("{} — Custom",p.name)}).unwrap_or(original);
    if merge.is_some_and(|p|p.kind=="ИМПОРТ"){list.retain(|p|p.name!=name);}else{let base=name.clone();let mut i=2;while list.iter().any(|p|p.name==name){name=format!("{base} {i}");i+=1;}}
    let pack=Pack{name,kind:"ИМПОРТ".into(),paths:map};list.push(pack.clone());atomic_json(&root.join("index.json"),&list)?;Ok(pack)
}
#[derive(Serialize,Deserialize)]struct Backup{key:String,bytes:Option<Vec<u8>>,expand:bool}
fn backupfile()->PathBuf{app_dir().join("cursor-backup.json")}
fn cursorroot()->PathBuf{app_dir().join("Cursors")}
pub fn apply(s:&Settings,pack:&Pack)->Res<usize>{
    let dir=cursorroot().join(now_id());let files=crate::art::generate(s,pack,&dir)?;
    let key=RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(r"Control Panel\Cursors",KEY_READ|KEY_WRITE)?;
    let backup=backupfile();
    if !backup.exists(){let mut old=Vec::new();for r in ROLES{let item=match key.get_raw_value(r.key){Ok(v)=>{if !matches!(v.vtype,REG_SZ|REG_EXPAND_SZ){return Err("Неожиданный тип параметра Windows".into());}Backup{key:r.key.into(),bytes:Some(v.bytes),expand:v.vtype==REG_EXPAND_SZ}},Err(e) if e.kind()==io::ErrorKind::NotFound=>Backup{key:r.key.into(),bytes:None,expand:false},Err(e)=>return Err(e.into())};old.push(item);}atomic_json(&backup,&old)?;}
    let result=(||->Res<usize>{
        for r in ROLES{let p=files.get(r.key).ok_or("Missing role")?;key.set_value(r.key,&p.to_string_lossy().as_ref())?;}
        unsafe{if SystemParametersInfoW(SPI_SETCURSORS,0,std::ptr::null_mut(),0)==0{return Err(io::Error::last_os_error().into());}}
        let mut applied=0;for r in ROLES{if matches!(r.id,32512|32513|32514|32515|32516|32642|32643|32644|32645|32646|32648|32649|32650){
            let h=unsafe{LoadCursorFromFileW(pathwide(files.get(r.key).unwrap()).as_ptr())};if !h.is_null(){unsafe{if SetSystemCursor(h,r.id as u32)!=0{applied+=1}else{DestroyCursor(h);}}}
        }}
        if applied!=13{return Err(format!("Только {applied}/13 стандартных ролей обновились").into());}
        fs::write(app_dir().join("active-scheme.txt"),format!("{}; {}; 17 files; {applied}/13 runtime cursor slots",pack.name,s.shape))?;
        // Only remove prior, verified generated cursor files owned by this program, never recurse.
        if let Ok(entries)=fs::read_dir(cursorroot()){for e in entries.flatten(){let p=e.path();if p==dir||!e.file_type().is_ok_and(|t|t.is_dir()&&!t.is_symlink()){continue;}let name=e.file_name().to_string_lossy().to_string();if !name.chars().all(|c|c.is_ascii_digit()||c=='-'){continue;}if let Ok(children)=fs::read_dir(&p){for item in children.flatten(){let f=item.path();if item.file_type().is_ok_and(|t|t.is_file()&&!t.is_symlink())&&is_cursor(&f){let _=fs::remove_file(f);}}}let _=fs::remove_dir(&p);}}
        Ok(applied)
    })();
    if result.is_err(){let _=restore();}result
}
pub fn restore()->Res<()>{
    let backup=backupfile();if backup.exists(){
        let old:Vec<Backup>=serde_json::from_slice(&fs::read(&backup)?)?;
        let key=RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(r"Control Panel\Cursors",KEY_READ|KEY_WRITE)?;
        for v in old{if !ROLES.iter().any(|r|r.key==v.key){continue;}let current=key.get_value::<String,_>(&v.key).unwrap_or_default();if !Path::new(&current).starts_with(cursorroot()){continue;}if let Some(bytes)=v.bytes{key.set_raw_value(&v.key,&RegValue{bytes,vtype:if v.expand{REG_EXPAND_SZ}else{REG_SZ}})?;}else{key.delete_value(&v.key)?;}}
        unsafe{if SystemParametersInfoW(SPI_SETCURSORS,0,std::ptr::null_mut(),0)==0{return Err(io::Error::last_os_error().into());}}
        fs::remove_file(backup)?;
    }else{unsafe{SystemParametersInfoW(SPI_SETCURSORS,0,std::ptr::null_mut(),0);}}Ok(())
}
pub fn snapshot()->Res<Vec<(String,Option<Vec<u8>>,Option<String>)>>{
    let k=RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Control Panel\Cursors")?;
    Ok(ROLES.iter().map(|r|{let v=k.get_raw_value(r.key).ok();(r.key.into(),v.as_ref().map(|a|a.bytes.clone()),v.map(|a|format!("{:?}",a.vtype)))}).collect())
}



pub fn should_restore_on_exit(keep_default:bool,updating:bool)->bool{!keep_default||updating}
fn run_command()->String{format!("\"{}\" --background",app_dir().join("CursorFluxRust.exe").display())}
pub fn autostart_enabled()->bool{
 RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run").ok()
  .and_then(|k|k.get_value::<String,_>("CursorFlux").ok()).is_some_and(|v|v.eq_ignore_ascii_case(&run_command()))
}
pub fn set_autostart(enabled:bool)->Res<()>{
 let (key,_)=RegKey::predef(HKEY_CURRENT_USER).create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
 let current=key.get_value::<String,_>("CursorFlux").ok();
 if current.as_ref().is_some_and(|v|!v.eq_ignore_ascii_case(&run_command())){return Err("В автозапуске уже есть другая запись CursorFlux; она не изменена.".into());}
 if enabled{key.set_value("CursorFlux",&run_command())?;}else if current.is_some(){key.delete_value("CursorFlux")?;}
 Ok(())
}
#[cfg(test)]mod settings_tests{
 use super::*;
 #[test]fn persist_default_logic(){assert!(should_restore_on_exit(false,false));assert!(!should_restore_on_exit(true,false));assert!(should_restore_on_exit(true,true));}
 #[test]fn settings_serialization(){let mut s=Settings::default();s.keep_default=true;let bytes=serde_json::to_vec(&s).unwrap();let round:Settings=serde_json::from_slice(&bytes).unwrap();assert!(round.keep_default);assert!(!serde_json::from_str::<Settings>("{}").unwrap().keep_default);}
 #[test]fn startup_command_safe(){let cmd=run_command();assert!(cmd.starts_with('"'));assert!(cmd.ends_with("CursorFluxRust.exe\" --background"));}
}
