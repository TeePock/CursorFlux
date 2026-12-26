use crate::{model::{self,Settings,Pack,ROLES,STYLES,Res,wide,pathwide},art,overlay::{Config,Engine}};
use std::{cell::RefCell,ptr::{null,null_mut},mem::{size_of,zeroed},path::PathBuf,time::Instant,io};
use windows_sys::Win32::{Foundation::*,Graphics::{Gdi::*,Dwm::DwmSetWindowAttribute},UI::{WindowsAndMessaging::*,Input::KeyboardAndMouse::*,Shell::*,Controls::Dialogs::*},System::{LibraryLoader::GetModuleHandleW,Com::{CoInitializeEx,CoUninitialize,CoTaskMemFree,COINIT_APARTMENTTHREADED}}};
const W:i32=1110;const H:i32=840;const BG:u32=rgb(15,18,24);const PANEL:u32=rgb(23,28,37);const TILE:u32=rgb(31,37,48);const STROKE:u32=rgb(47,59,73);const TEXT:u32=rgb(234,239,247);const MUTED:u32=rgb(150,163,183);const ACC:u32=rgb(72,224,208);const SELECT:u32=rgb(30,58,61);
fn hover_id(x:i32,y:i32)->i32{
 let buttons=[R(736,11,226,39),R(978,7,54,49),R(1039,7,58,49),R(40,145,109,91),R(155,145,109,91),R(40,447,111,36),R(156,447,112,36),R(40,488,228,28),R(800,319,128,34),R(934,319,152,34),R(24,766,260,49),R(752,770,109,41),R(872,766,214,49)];
 for(i,r)in buttons.iter().enumerate(){if r.hit(x,y){return i as i32;}}
 for i in 0..17{if role_rect(i).hit(x,y){return 100+i as i32;}}
 if R(40,275,228,163).hit(x,y){return 200+(y-275)/32;}
 -1
}
const TRAY_MSG:u32=WM_APP+10;const CMD_SHOW:usize=1;const CMD_RESET:usize=2;const CMD_EXIT:usize=3;
const TIMER_PREVIEW:usize=7;
const COLORS:[[u8;3];6]=[[46,216,203],[92,162,255],[174,132,255],[244,205,127],[255,97,128],[255,255,255]];
const fn rgb(r:u8,g:u8,b:u8)->u32{r as u32|(g as u32)<<8|(b as u32)<<16}
#[derive(Clone,Copy)]struct R(i32,i32,i32,i32);
impl R {fn rect(self)->RECT{RECT{left:self.0,top:self.1,right:self.0+self.2,bottom:self.1+self.3}}fn hit(self,x:i32,y:i32)->bool{x>=self.0&&x<self.0+self.2&&y>=self.1&&y<self.1+self.3}}
const PREVIEW:R=R(550,96,520,187);
const SLIDER_SIZE:R=R(378,618,158,24);const SLIDER_SMOOTH:R=R(686,618,123,24);
const SLIDER_LENGTH:R=R(378,656,158,24);const SLIDER_WIDTH:R=R(686,656,123,24);
const SLIDER_RESPONSE:R=R(378,696,158,24);
struct Canvas{dc:HDC}
impl Canvas{
 unsafe fn fill(&self,r:R,c:u32){unsafe{let b=CreateSolidBrush(c);FillRect(self.dc,&r.rect(),b);DeleteObject(b);}}
 unsafe fn round(&self,r:R,rad:i32,c:u32,edge:u32){unsafe{let b=CreateSolidBrush(c);let p=CreatePen(PS_SOLID,1,edge);let ob=SelectObject(self.dc,b);let op=SelectObject(self.dc,p);RoundRect(self.dc,r.0,r.1,r.0+r.2,r.1+r.3,rad,rad);SelectObject(self.dc,ob);SelectObject(self.dc,op);DeleteObject(b);DeleteObject(p);}}
 unsafe fn line(&self,x:i32,y:i32,x2:i32,y2:i32,c:u32,w:i32){unsafe{let p=CreatePen(PS_SOLID,w,c);let old=SelectObject(self.dc,p);MoveToEx(self.dc,x,y,null_mut());LineTo(self.dc,x2,y2);SelectObject(self.dc,old);DeleteObject(p);}}
 unsafe fn ellipse(&self,r:R,c:u32,edge:u32){unsafe{let b=CreateSolidBrush(c);let p=CreatePen(PS_SOLID,1,edge);let ob=SelectObject(self.dc,b);let op=SelectObject(self.dc,p);Ellipse(self.dc,r.0,r.1,r.0+r.2,r.1+r.3);SelectObject(self.dc,ob);SelectObject(self.dc,op);DeleteObject(b);DeleteObject(p);}}
 unsafe fn text(&self,r:R,s:&str,size:i32,color:u32,bold:bool,align:u32){unsafe{
    // Grayscale supersampled glyph mask. Downsample 2x before compositing: no ClearType RGB fringing.
    if r.2<=0||r.3<=0||s.is_empty(){return;}
    let (w,h)=(r.2*2,r.3*2);let dc=CreateCompatibleDC(self.dc);if dc.is_null(){return;}
    let mut info:BITMAPINFO=zeroed();info.bmiHeader.biSize=size_of::<BITMAPINFOHEADER>()as u32;info.bmiHeader.biWidth=w;info.bmiHeader.biHeight=-h;info.bmiHeader.biPlanes=1;info.bmiHeader.biBitCount=32;info.bmiHeader.biCompression=BI_RGB;
    let mut bits=null_mut();let bmp=CreateDIBSection(dc,&info,DIB_RGB_COLORS,&mut bits,null_mut(),0);
    if bmp.is_null()||bits.is_null(){DeleteDC(dc);return;}
    let oldbmp=SelectObject(dc,bmp);let data=std::slice::from_raw_parts_mut(bits.cast::<u32>(),(w*h)as usize);data.fill(0);
    let name=wide("Segoe UI");let font=CreateFontW(-size*2,0,0,0,if bold{600}else{400},0,0,0,DEFAULT_CHARSET as u32,OUT_DEFAULT_PRECIS as u32,CLIP_DEFAULT_PRECIS as u32,ANTIALIASED_QUALITY as u32,DEFAULT_PITCH as u32,name.as_ptr());
    let oldfont=SelectObject(dc,font);SetBkMode(dc,TRANSPARENT as i32);SetTextColor(dc,0xFFFFFF);let t=wide(s);let mut rect=RECT{left:0,top:0,right:w,bottom:h};DrawTextW(dc,t.as_ptr(),t.len()as i32-1,&mut rect,DT_SINGLELINE|DT_VCENTER|DT_END_ELLIPSIS|align);GdiFlush();
    let (red,green,blue)=(color&255,(color>>8)&255,(color>>16)&255);
    let gray=|v:u32|((v&255)+((v>>8)&255)+((v>>16)&255))/3;
    for y in 0..r.3 as usize{for x in 0..r.2 as usize{
      let i=2*y*w as usize+2*x;let a=(gray(data[i])+gray(data[i+1])+gray(data[i+w as usize])+gray(data[i+w as usize+1])+2)/4;
      data[y*w as usize+x]=(a<<24)|((red*a/255)<<16)|((green*a/255)<<8)|(blue*a/255);
    }}
    let blend=BLENDFUNCTION{BlendOp:AC_SRC_OVER as u8,BlendFlags:0,SourceConstantAlpha:255,AlphaFormat:AC_SRC_ALPHA as u8};AlphaBlend(self.dc,r.0,r.1,r.2,r.3,dc,0,0,r.2,r.3,blend);
    SelectObject(dc,oldfont);SelectObject(dc,oldbmp);DeleteObject(font);DeleteObject(bmp);DeleteDC(dc);
 }}

 unsafe fn button(&self,r:R,s:&str,selected:bool,primary:bool,hover:bool){unsafe{
    let c=if primary{ACC}else if selected{SELECT}else if hover{rgb(39,47,61)}else{TILE};let edge=if selected{ACC}else if primary{ACC}else{STROKE};self.round(r,11,c,edge);self.text(r,s,14,if primary{BG}else{TEXT},true,DT_CENTER);
 }}
 unsafe fn glyph(&self,r:R,s:&Settings,pack:&Pack,key:&str,phase:f32,bg:u32){unsafe{
    if let Some(path)=pack.paths.get(key).filter(|p|p.is_file()){let h=LoadCursorFromFileW(pathwide(path).as_ptr());if !h.is_null(){let step=anim_step(path,phase);let ok=DrawIconEx(self.dc,r.0,r.1,h,r.2,r.3,step,null_mut(),DI_NORMAL);let ok=ok!=0||DrawIconEx(self.dc,r.0,r.1,h,r.2,r.3,0,null_mut(),DI_NORMAL)!=0;DestroyCursor(h);if ok{return;}}}
    let image=art::draw(key,r.2 as u32,s,phase);let data=image.data();let mut buf=Vec::with_capacity(data.len());let red=bg as u8;let green=(bg>>8)as u8;let blue=(bg>>16)as u8;
    for px in data.chunks_exact(4){let a=255-px[3]as u32;buf.extend([(px[2]as u32+blue as u32*a/255).min(255)as u8,(px[1]as u32+green as u32*a/255).min(255)as u8,(px[0]as u32+red as u32*a/255).min(255)as u8,0]);}
    let mut info:BITMAPINFO=zeroed();info.bmiHeader.biSize=size_of::<BITMAPINFOHEADER>()as u32;info.bmiHeader.biWidth=r.2;info.bmiHeader.biHeight=-r.3;info.bmiHeader.biPlanes=1;info.bmiHeader.biBitCount=32;info.bmiHeader.biCompression=BI_RGB;
    StretchDIBits(self.dc,r.0,r.1,r.2,r.3,0,0,r.2,r.3,buf.as_ptr().cast(),&info,DIB_RGB_COLORS,SRCCOPY);
 }}
 unsafe fn slider(&self,r:R,label:&str,val:f32,min:f32,max:f32,display:&str){unsafe{
    self.text(R(r.0-78,r.1,76,r.3),label,13,MUTED,false,DT_LEFT);
    let mid=r.1+r.3/2;let x=r.0+((r.2-5)as f32*((val-min)/(max-min)).clamp(0.,1.))as i32;self.line(r.0,mid,r.0+r.2,mid,STROKE,4);self.line(r.0,mid,x,mid,ACC,4);self.ellipse(R(x-5,mid-5,10,10),ACC,ACC);self.text(R(r.0+r.2+10,r.1,53,r.3),display,13,ACC,true,DT_LEFT);
 }}
}
#[derive(Clone,Debug)]enum UpdateState{Idle,Checking,Current,Available(crate::updater::Release),Downloading,Error}
enum UpdateMsg{Checked(Result<Option<crate::updater::Release>,String>),Prepared(Result<PathBuf,String>)}
fn role_rect(i:usize)->R{R(300+(i%6)as i32*130,382+(i/6)as i32*59,124,54)}

struct Studio {
 settings:Settings,draft:Settings,packs:Vec<Pack>,chosen:usize,role:usize,scroll:usize,status:String,engine:Engine,
 active:bool,hover:(i32,i32),slider:Option<u8>,dragging:bool,hex:String,hex_edit:bool,clock:Instant,memory:Option<BackBuffer>,tray:NOTIFYICONDATAW,update_state:UpdateState,update_rx:Option<std::sync::mpsc::Receiver<UpdateMsg>>,settings_page:bool,autostart:bool,force_restore:bool,
}
struct BackBuffer{dc:HDC,bmp:HBITMAP,old:HGDIOBJ}
impl BackBuffer{unsafe fn new(screen:HDC)->Self{unsafe{let dc=CreateCompatibleDC(screen);let bmp=CreateCompatibleBitmap(screen,W,H);let old=SelectObject(dc,bmp);Self{dc,bmp,old}}}}
impl Drop for BackBuffer{fn drop(&mut self){unsafe{SelectObject(self.dc,self.old);DeleteObject(self.bmp);DeleteDC(self.dc);}}}
impl Studio{
 fn new(s:Settings,active:bool)->Self{let packs=model::catalog();let chosen=packs.iter().position(|p|p.name==s.pack_name).unwrap_or(0);let hex=fmt_hex(&s);let engine=Engine::start(Config::from(&s,active),false);Self{settings:s.clone(),draft:s,packs,chosen,role:0,scroll:0,status:if active{"СХЕМА ПРИМЕНЕНА".into()}else{"ГОТОВ К НАСТРОЙКЕ".into()},engine,active,hover:(-1,-1),slider:None,dragging:false,hex,hex_edit:false,clock:Instant::now(),memory:None,tray:unsafe{zeroed()},update_state:UpdateState::Idle,update_rx:None,settings_page:false,autostart:model::autostart_enabled(),force_restore:false}}
 fn pack(&self)->&Pack{&self.packs[self.chosen]}
 fn select_pack(&mut self,i:usize){if i>=self.packs.len(){return;}self.chosen=i;self.draft.pack_name=self.pack().name.clone();if matches!(self.pack().name.as_str(),"ION"|"ORBIT"){self.draft.scheme=self.pack().name.clone();self.draft.trail_enabled=true;}else{self.draft.scheme="SYSTEM".into();self.draft.trail_enabled=false;}self.status="НАСТРОЙ КУРСОР И ПРИМЕНИ".into();}
 fn cycle(&mut self){let k=ROLES[self.role].key;if self.pack().paths.contains_key(k){self.status="У ФАЙЛА СВОЯ ФОРМА".into();return;}let i=STYLES.iter().position(|s|*s==self.draft.style(k)).unwrap_or(0);self.draft.overrides.insert(k.into(),STYLES[(i+1)%4].into());}
 fn refresh_catalog(&mut self,name:&str){self.packs=model::catalog();self.chosen=self.packs.iter().position(|p|p.name==name).unwrap_or(0);self.scroll=self.chosen.saturating_sub(6);}
 fn apply(&mut self)->Res<()>{let p=self.pack().clone();self.engine.update(&self.settings,false);match model::apply(&self.draft,&p){Ok(_)=>{self.settings=self.draft.clone();self.settings.enabled=true;self.settings.save()?;self.active=true;self.engine.update(&self.settings,true);self.status="СХЕМА ПРИМЕНЕНА".into();Ok(())},Err(e)=>{self.active=false;self.engine.update(&self.settings,false);Err(e)}}}
 fn reset(&mut self,persist:bool)->Res<()>{self.engine.update(&self.settings,false);model::restore()?;self.active=false;if persist{self.settings.enabled=false;self.settings.keep_default=false;self.draft.keep_default=false;self.settings.save()?;}self.status="СИСТЕМНЫЙ КУРСОР ВОССТАНОВЛЕН".into();Ok(())}
 fn finish_exit(&mut self){self.engine.update(&self.settings,false);if model::should_restore_on_exit(self.settings.keep_default,self.force_restore){let _=model::restore();}self.active=false;}
 fn color(&mut self,c:[u8;3]){self.draft.accent=(0xff000000u32|((c[0]as u32)<<16)|((c[1]as u32)<<8)|c[2]as u32)as i32;self.hex=fmt_hex(&self.draft);self.hex_edit=false;}
 fn accept_hex(&mut self){let h=self.hex.trim_start_matches('#');if h.len()==6{if let Ok(v)=u32::from_str_radix(h,16){self.color([(v>>16)as u8,(v>>8)as u8,v as u8]);return;}}self.status="ЦВЕТ: ВПИШИ 6 ЗНАКОВ HEX".into();}
 unsafe fn render(&mut self,hwnd:HWND){unsafe{
    let mut ps:PAINTSTRUCT=zeroed();let dc=BeginPaint(hwnd,&mut ps);
    if self.memory.is_none(){self.memory=Some(BackBuffer::new(dc));}
    let c=Canvas{dc:self.memory.as_ref().unwrap().dc};
    let rc=ps.rcPaint;
    if !self.settings_page&&rc.left>=PREVIEW.0&&rc.top>=PREVIEW.1&&rc.right<=PREVIEW.0+PREVIEW.2&&rc.bottom<=PREVIEW.1+PREVIEW.3{self.draw_preview(&c);}else{self.draw_all(&c);}
    BitBlt(dc,rc.left,rc.top,rc.right-rc.left,rc.bottom-rc.top,c.dc,rc.left,rc.top,SRCCOPY);EndPaint(hwnd,&ps);
 }}
 unsafe fn draw_all(&self,c:&Canvas){unsafe{
    c.fill(R(0,0,W,H),BG);c.round(R(0,0,W,H),20,BG,STROKE);
    // Integrated window chrome: generous target sizes, real strokes for window icons.
    c.ellipse(R(22,16,24,24),SELECT,ACC);c.text(R(23,14,23,26),"➤",15,ACC,true,DT_CENTER);
    c.text(R(56,7,130,42),"CursorFlux",20,TEXT,true,DT_LEFT);
    c.text(R(189,8,194,41),&format!("RUST / {}",crate::updater::VERSION),12,MUTED,false,DT_LEFT);
    c.button(R(577,11,145,39),if self.settings_page{"Назад"}else{"⚙ Настройки"},self.settings_page,false,R(577,11,145,39).hit(self.hover.0,self.hover.1));c.button(R(736,11,226,39),&self.update_label(),matches!(self.update_state,UpdateState::Available(_)),false,R(736,11,226,39).hit(self.hover.0,self.hover.1));
    for (r,close) in [(R(978,7,54,49),false),(R(1039,7,58,49),true)]{
      let hover=r.hit(self.hover.0,self.hover.1);c.round(r,11,if hover&&close{rgb(83,38,47)}else if hover{TILE}else{BG},if hover{STROKE}else{BG});
      let x=r.0+r.2/2;let y=r.1+r.3/2;
      if close{c.line(x-7,y-7,x+7,y+7,if hover{TEXT}else{MUTED},2);c.line(x-7,y+7,x+7,y-7,if hover{TEXT}else{MUTED},2);}else{c.line(x-8,y+5,x+8,y+5,if hover{TEXT}else{MUTED},2);}
    }
    c.line(24,62,1086,62,STROKE,1);if self.settings_page{self.draw_settings(c);return;}
    // Sidebar: curated motion profiles first, installed schemes underneath.
    c.round(R(24,80,260,660),18,PANEL,STROKE);
    c.text(R(40,91,224,33),"Библиотека",21,TEXT,true,DT_LEFT);
    c.text(R(40,120,224,19),"ЭФФЕКТЫ ДВИЖЕНИЯ",11,MUTED,true,DT_LEFT);
    for (i,(name,subtitle,color)) in [("ION","Мягкий след",ACC),("ORBIT","Инерция",rgb(184,143,255))].into_iter().enumerate(){
      let r=R(40+i as i32*115,145,109,91);let sel=self.chosen==i;let bg=if sel{if i==0{SELECT}else{rgb(42,34,65)}}else{rgb(27,32,43)};
      c.round(r,12,bg,if sel{color}else{bg});
      if i==0{c.line(r.0+15,r.1+32,r.0+35,r.1+25,rgb(26,104,97),2);c.line(r.0+33,r.1+25,r.0+55,r.1+19,color,2);c.ellipse(R(r.0+52,r.1+16,6,6),color,color);}
      else{let old=SelectObject(c.dc,GetStockObject(NULL_BRUSH));let pen=CreatePen(PS_SOLID,1,color);let op=SelectObject(c.dc,pen);Ellipse(c.dc,r.0+26,r.1+12,r.0+59,r.1+45);SelectObject(c.dc,old);SelectObject(c.dc,op);DeleteObject(pen);c.ellipse(R(r.0+49,r.1+23,6,6),color,color);}
      c.text(R(r.0+12,r.1+45,r.2-20,21),name,19,if sel{color}else{TEXT},true,DT_LEFT);
      c.text(R(r.0+12,r.1+67,r.2-16,16),subtitle,11,MUTED,false,DT_LEFT);
    }
    c.text(R(40,247,202,25),"УСТАНОВЛЕННЫЕ",11,MUTED,true,DT_LEFT);c.text(R(242,247,25,25),&self.packs.len().saturating_sub(2).to_string(),11,MUTED,false,DT_RIGHT);
    let list=R(40,275,228,163);
    for row in 0..5{let i=self.scroll+row+2;if i>=self.packs.len(){break;}let y=list.1+row as i32*32;let rect=R(list.0,y,list.2-11,30);let active=i==self.chosen;
      if active{c.round(rect,8,SELECT,SELECT);c.line(rect.0+1,y+5,rect.0+1,y+25,ACC,2);}
      else if rect.hit(self.hover.0,self.hover.1){c.round(rect,8,TILE,TILE);}
      let p=&self.packs[i];c.text(R(rect.0+9,y,rect.2-70,30),&p.name,13,if active{ACC}else{TEXT},active,DT_LEFT);c.text(R(rect.0+rect.2-60,y,57,30),&p.kind,9,MUTED,false,DT_RIGHT);
    }
    if self.packs.len()>7{let max=self.packs.len()-7;let h=(163*5/self.packs.len().saturating_sub(2)).max(25)as i32;let y=275+((163-h)as usize*self.scroll/max)as i32;c.round(R(264,275,3,163),3,STROKE,STROKE);c.round(R(263,y,5,h),5,MUTED,MUTED);}
    c.button(R(40,447,111,36),"+ Файл / ZIP",false,false,R(40,447,111,36).hit(self.hover.0,self.hover.1));c.button(R(156,447,112,36),"Папка",false,false,R(156,447,112,36).hit(self.hover.0,self.hover.1));
    c.text(R(40,488,228,28),"↻  Обновить список",13,ACC,true,DT_CENTER);c.line(40,522,268,522,STROKE,1);
    c.text(R(40,530,228,24),"ФОРМА",11,MUTED,true,DT_LEFT);
    for (i,t) in STYLES.iter().enumerate(){let r=R(40+(i%2)as i32*115,558+(i/2)as i32*35,109,31);let chosen=self.draft.shape==*t;let color=if chosen{ACC}else{MUTED};let bg=if chosen{SELECT}else{PANEL};c.round(r,7,bg,if chosen{ACC}else{STROKE});c.text(r,t,13,color,chosen,DT_CENTER);}
    c.text(R(40,635,228,19),"ЦВЕТ",11,MUTED,true,DT_LEFT);
    for i in 0..6{let color=COLORS[i];let chosen=self.draft.rgb()==color;let r=R(40+i as i32*37,660,31,31);let k=rgb(color[0],color[1],color[2]);if chosen{c.ellipse(r,ACC,ACC);c.ellipse(R(r.0+3,r.1+3,25,25),PANEL,PANEL);}c.ellipse(R(r.0+5,r.1+5,21,21),k,k);}
    c.round(R(40,698,148,30),8,if self.hex_edit{TILE}else{BG},if self.hex_edit{ACC}else{STROKE});c.text(R(49,698,135,30),&self.hex,15,TEXT,false,DT_LEFT);c.button(R(195,698,73,30),"OK",false,false,false);
    // The hero preview takes the visual lead instead of a wall of boxes.
    c.round(R(300,80,786,220),18,PANEL,STROKE);
    let color=self.draft.rgb();let highlight=rgb(color[0],color[1],color[2]);
    c.text(R(322,94,205,23),"MOTION STUDIO",11,MUTED,true,DT_LEFT);
    let name=&self.pack().name;let name_size=if name.chars().count()>17{18}else if name.chars().count()>10{23}else{32};c.text(R(322,118,217,46),name,name_size,TEXT,true,DT_LEFT);
    let desc=if self.draft.scheme=="ORBIT"{"Точка + инерционное кольцо"}else if self.draft.scheme=="ION"{"Минималистичная стрелка"}else{"Нативная схема Windows"};
    c.text(R(322,166,224,34),desc,13,MUTED,false,DT_LEFT);
    c.line(322,212,532,212,STROKE,1);if self.draft.scheme=="SYSTEM"{c.text(R(322,218,214,34),"Оригинальные файлы",15,TEXT,true,DT_LEFT);}else{c.ellipse(R(322,230,9,9),highlight,highlight);c.text(R(339,218,191,34),&format!("{}  /  {} px",fmt_hex(&self.draft),self.draft.pointer_size),15,TEXT,true,DT_LEFT);}
    c.text(R(322,253,213,25),if self.active&&self.draft.pack_name==self.settings.pack_name{"●  Схема активна"}else if self.active{"○  Выбран другой набор"}else{"○  Не применено"},12,if self.active{ACC}else{MUTED},false,DT_LEFT);
    self.draw_preview(c);
    // Flat icon grid: only the selected/hovered role has a surface.
    c.text(R(300,312,300,35),"Указатели",22,TEXT,true,DT_LEFT);c.text(R(300,347,498,25),&format!("{}  ·  {}  /  17",ROLES[self.role].hint,self.role+1),13,MUTED,false,DT_LEFT);
    c.button(R(800,319,128,34),"Форма",false,false,false);c.button(R(934,319,152,34),"Импорт в роль",false,false,false);
    for (i,r) in ROLES.iter().enumerate(){
      let rect=role_rect(i);let active=i==self.role;let hover=rect.hit(self.hover.0,self.hover.1);let bg=if active{SELECT}else if hover{TILE}else{BG};
      if active||hover{c.round(rect,9,bg,if active{ACC}else{bg});}
      c.glyph(R(rect.0+6,rect.1+8,35,35),&self.draft,self.pack(),r.key,0.,bg);
      c.text(R(rect.0+43,rect.1+3,rect.2-44,23),r.label,13,if active{ACC}else{TEXT},active,DT_LEFT);
      c.text(R(rect.0+43,rect.1+27,rect.2-44,19),if self.pack().paths.contains_key(r.key){"Файл"}else{self.draft.style(r.key)},11,MUTED,false,DT_LEFT);
    }
    c.line(300,566,1086,566,STROKE,1);
    c.text(R(300,579,400,29),"Движение и размер",19,TEXT,true,DT_LEFT);
    c.slider(SLIDER_SIZE,"Размер",self.draft.pointer_size as f32,12.,26.,&format!("{} px",self.draft.pointer_size));
    c.slider(SLIDER_SMOOTH,"Сглаж.",self.draft.smoothness as f32,1.,4.,&format!("{}/4",self.draft.smoothness));
    c.slider(SLIDER_LENGTH,"След, мс",self.draft.trail_milliseconds as f32,70.,330.,&self.draft.trail_milliseconds.to_string());
    c.slider(SLIDER_WIDTH,"Толщина",self.draft.trail_width,1.2,5.,&format!("{:.1}",self.draft.trail_width));
    c.slider(SLIDER_RESPONSE,"ORBIT, мс",self.draft.orbit_response as f32,12.,65.,&self.draft.orbit_response.to_string());
    c.button(R(872,618,214,31),if self.draft.trail_enabled{"Эффект включён"}else{"Эффект выключен"},self.draft.trail_enabled,false,false);
    c.button(R(872,656,214,31),if self.draft.suspend_fullscreen{"Пауза в играх: вкл"}else{"Пауза в играх: выкл"},self.draft.suspend_fullscreen,false,false);
    c.button(R(609,696,204,30),if self.draft.click_pulse{"Пульс ORBIT: вкл"}else{"Пульс ORBIT: выкл"},self.draft.click_pulse,false,false);
    c.line(24,750,1086,750,STROKE,1);
    c.button(R(24,766,260,49),"Вернуть системный курсор",false,false,false);
    c.text(R(300,766,443,25),&self.status,12,ACC,true,DT_LEFT);
    c.text(R(300,792,443,19),"Схема применяется после нажатия кнопки.",11,MUTED,false,DT_LEFT);
    c.button(R(752,770,109,41),"Выйти",false,false,false);c.button(R(872,766,214,49),"ПРИМЕНИТЬ",false,true,false);
 }}
 unsafe fn draw_settings(&self,c:&Canvas){unsafe{
    c.text(R(28,85,1010,55),"Настройки приложения",30,TEXT,true,DT_LEFT);
    c.text(R(30,143,1000,30),"Схема Windows и запуск приложения — независимые настройки.",15,MUTED,false,DT_LEFT);
    c.round(R(24,194,1062,180),18,PANEL,STROKE);
    c.text(R(46,211,780,35),"Курсор по умолчанию",23,TEXT,true,DT_LEFT);
    c.text(R(46,250,990,29),"Системная форма останется после полного выхода из CursorFlux.",15,MUTED,false,DT_LEFT);
    c.text(R(46,279,990,29),"След и кольцо требуют работающего приложения. Для них можно включить автозапуск.",14,MUTED,false,DT_LEFT);
    c.text(R(46,327,645,30),if self.settings.keep_default{"Сохранение включено: «Применить» меняет схему по умолчанию"}else{"При выходе схема Windows восстанавливается"},14,if self.settings.keep_default{ACC}else{MUTED},true,DT_LEFT);
    c.button(R(698,316,365,45),if self.settings.keep_default{"Сбрасывать при выходе"}else{"Сделать выбранную схему по умолчанию"},self.settings.keep_default,false,false);
    c.round(R(24,395,1062,165),18,PANEL,STROKE);
    c.text(R(46,410,850,40),"Запуск вместе с Windows",23,TEXT,true,DT_LEFT);
    c.text(R(46,456,985,28),"CursorFlux запустится тихо в трее после входа в Windows.",15,MUTED,false,DT_LEFT);
    c.text(R(46,510,453,30),if self.autostart{"Автозапуск включён"}else{"Автозапуск выключен"},14,if self.autostart{ACC}else{MUTED},true,DT_LEFT);
    c.button(R(810,503,253,42),if self.autostart{"Отключить автозапуск"}else{"Включить автозапуск"},self.autostart,false,false);
    c.round(R(24,581,1062,130),18,PANEL,STROKE);
    c.text(R(46,597,850,33),"Обновления",20,TEXT,true,DT_LEFT);
    c.text(R(46,635,965,27),"Версии проверяются по тегам приватного GitHub. Загрузка и установка — только по твоему нажатию.",14,MUTED,false,DT_LEFT);
    c.text(R(46,668,965,25),&format!("Текущая версия: {}",crate::updater::VERSION),14,ACC,true,DT_LEFT);
    c.line(24,750,1086,750,STROKE,1);c.button(R(24,766,260,49),"Вернуть системный курсор",false,false,false);c.text(R(300,766,550,48),&self.status,13,ACC,true,DT_LEFT);
    c.button(R(872,766,214,49),"НАЗАД В СТУДИЮ",false,true,false);
 }}

 unsafe fn draw_preview(&self,c:&Canvas){unsafe{
    let deep=rgb(12,17,25);c.round(PREVIEW,15,deep,rgb(36,47,63));
    let saved=SaveDC(c.dc);IntersectClipRect(c.dc,PREVIEW.0+3,PREVIEW.1+3,PREVIEW.0+PREVIEW.2-3,PREVIEW.1+PREVIEW.3-3);
    let role=ROLES[self.role].key;
    c.text(R(PREVIEW.0+16,PREVIEW.1+7,255,24),&format!("LIVE PREVIEW  /  {}",ROLES[self.role].label.to_uppercase()),12,MUTED,true,DT_LEFT);
    c.text(R(PREVIEW.0+PREVIEW.2-108,PREVIEW.1+7,94,24),"MOTION",12,MUTED,false,DT_RIGHT);
    let t=self.clock.elapsed().as_secs_f32();
    // Any installed/imported scheme and every role receive two actual, contrast-safe cursor samples.
    if self.draft.scheme=="SYSTEM"||self.role!=0{
      let light=rgb(223,230,239);let dark=rgb(19,27,39);
      c.round(R(PREVIEW.0+16,PREVIEW.1+39,240,128),13,light,light);c.round(R(PREVIEW.0+265,PREVIEW.1+39,239,128),13,dark,STROKE);
      c.text(R(PREVIEW.0+29,PREVIEW.1+44,115,22),"СВЕТЛЫЙ ФОН",11,rgb(77,90,111),true,DT_LEFT);c.text(R(PREVIEW.0+278,PREVIEW.1+44,115,22),"ТЁМНЫЙ ФОН",11,MUTED,true,DT_LEFT);
      let phase=t*360.;let dx=(35.*(t*1.6).sin())as i32;let dy=(13.*(t*3.).sin())as i32;
      for (center,bg) in [(PREVIEW.0+136,light),(PREVIEW.0+384,dark)]{
        c.glyph(R(center-24+dx,PREVIEW.1+89+dy,48,48),&self.draft,self.pack(),role,phase,bg);
      }
      RestoreDC(c.dc,saved);return;
    }
    for yy in (PREVIEW.1+18..PREVIEW.1+PREVIEW.3-10).step_by(23){for xx in (PREVIEW.0+18..PREVIEW.0+PREVIEW.2-10).step_by(23){SetPixelV(c.dc,xx,yy,rgb(39,51,65));}}
    let center=PREVIEW.0 as f32+PREVIEW.2 as f32/2.;let mid=PREVIEW.1 as f32+PREVIEW.3 as f32/2.+8.;
    let pos=|n:f32|(center+175.*(n*1.35).sin(),mid+43.*(n*2.7).sin());let (x,y)=pos(t);
    let color=self.draft.rgb();let cc=rgb(color[0],color[1],color[2]);
    if self.draft.trail_enabled&&self.draft.scheme=="ORBIT"{
      let (rx,ry)=pos(t-self.draft.orbit_response as f32/1000.);
      let click_phase=(t%2.1)/0.22;let pulse=if self.draft.click_pulse&&click_phase<1.{(std::f32::consts::PI*click_phase).sin()*4.5}else{0.};
      let radius=8.+self.draft.pointer_size as f32*0.36+pulse;
      let old=SelectObject(c.dc,GetStockObject(NULL_BRUSH));let pen=CreatePen(PS_SOLID,1,rgb((color[0]as f32*0.7)as u8,(color[1]as f32*0.7)as u8,(color[2]as f32*0.7)as u8));let oldp=SelectObject(c.dc,pen);Ellipse(c.dc,(rx-radius)as i32,(ry-radius)as i32,(rx+radius)as i32,(ry+radius)as i32);SelectObject(c.dc,old);SelectObject(c.dc,oldp);DeleteObject(pen);
      let r=(self.draft.pointer_size as f32*0.15).max(2.)as i32;c.ellipse(R(x as i32-r,y as i32-r,r*2,r*2),cc,cc);
    }else if self.draft.trail_enabled&&self.draft.scheme=="ION"{
      for i in 0..28{let span=self.draft.trail_milliseconds as f32/1000.;let (ax,ay)=pos(t-(28-i)as f32*span/28.);let (bx,by)=pos(t-(27-i)as f32*span/28.);let v=(i as f32+1.)/28.;c.line(ax as i32,ay as i32,bx as i32,by as i32,rgb((color[0]as f32*v)as u8,(color[1]as f32*v)as u8,(color[2]as f32*v)as u8),1.max((self.draft.trail_width*v)as i32));}
      let sc=self.draft.pointer_size as f32/20.;let mut pts=[POINT{x:x as i32,y:y as i32},POINT{x:(x+1.8*sc)as i32,y:(y+17.*sc)as i32},POINT{x:(x+6.8*sc)as i32,y:(y+10.*sc)as i32},POINT{x:(x+14.*sc)as i32,y:(y+9.*sc)as i32}];let b=CreateSolidBrush(cc);let pen=CreatePen(PS_SOLID,1,deep);let ob=SelectObject(c.dc,b);let op=SelectObject(c.dc,pen);Polygon(c.dc,pts.as_mut_ptr(),4);SelectObject(c.dc,ob);SelectObject(c.dc,op);DeleteObject(b);DeleteObject(pen);
    }else{let(hx,hy)=art::hot("Arrow",32,&self.draft);c.glyph(R(x as i32-hx as i32,y as i32-hy as i32,32,32),&self.draft,self.pack(),"Arrow",0.,deep);}
    RestoreDC(c.dc,saved);
 }}

 fn slider_at(&self,x:i32,y:i32)->Option<u8>{[SLIDER_SIZE,SLIDER_SMOOTH,SLIDER_LENGTH,SLIDER_WIDTH,SLIDER_RESPONSE].iter().position(|r|r.hit(x,y)).map(|i|i as u8)}
 fn slide(&mut self,i:u8,x:i32){let r=[SLIDER_SIZE,SLIDER_SMOOTH,SLIDER_LENGTH,SLIDER_WIDTH,SLIDER_RESPONSE][i as usize];let v=((x-r.0)as f32/r.2 as f32).clamp(0.,1.);match i{0=>self.draft.pointer_size=(12.+14.*v).round()as u32,1=>self.draft.smoothness=(1.+3.*v).round()as u32,2=>self.draft.trail_milliseconds=(70.+260.*v).round()as u32,3=>self.draft.trail_width=((1.2+3.8*v)*10.).round()/10.,_=>self.draft.orbit_response=(12.+53.*v).round()as u32}}
 fn select_card(&mut self,x:i32,y:i32)->bool{for i in 0..ROLES.len(){if role_rect(i).hit(x,y){self.role=i;return true;}}false}
 unsafe fn click(&mut self,hwnd:HWND,x:i32,y:i32){unsafe{
   let r=|xx,yy,w,h|R(xx,yy,w,h).hit(x,y);
   if r(978,7,54,49){ShowWindow(hwnd,SW_MINIMIZE);return;}if r(1039,7,58,49){ShowWindow(hwnd,SW_HIDE);return;}
   if r(736,11,226,39){self.update_click(hwnd);return;}if r(577,11,145,39){self.settings_page=!self.settings_page;self.autostart=model::autostart_enabled();return;}if self.settings_page{if r(698,316,365,45){if self.settings.keep_default{self.settings.keep_default=false;self.draft.keep_default=false;if let Err(e)=self.settings.save(){self.error(hwnd,e);}else{self.status="ПРИ ВЫХОДЕ ВОССТАНОВИТСЯ WINDOWS".into();}}else{self.draft.keep_default=true;if let Err(e)=self.apply(){self.error(hwnd,e);}else{self.status="СХЕМА УСТАНОВЛЕНА ПО УМОЛЧАНИЮ".into();}}return;}if r(810,503,253,42){let enabled=!self.autostart;match model::set_autostart(enabled){Ok(())=>{self.autostart=enabled;self.status=if enabled{"АВТОЗАПУСК ВКЛЮЧЁН".into()}else{"АВТОЗАПУСК ВЫКЛЮЧЕН".into()};},Err(e)=>self.error(hwnd,e)}return;}if r(24,766,260,49){if let Err(e)=self.reset(true){self.error(hwnd,e);}return;}if r(872,766,214,49){self.settings_page=false;return;}return;}
   if let Some(i)=self.slider_at(x,y){self.slider=Some(i);SetCapture(hwnd);self.slide(i,x);return;}
   if r(40,145,109,91){self.select_pack(0);return;}if r(155,145,109,91){self.select_pack(1);return;}
   if r(40,275,228,163){if x>=263&&self.packs.len()>7{let max=self.packs.len()-7;self.scroll=((y-275)as usize*max/163).min(max);}else{self.select_pack(self.scroll+2+((y-275)/32)as usize);}return;}
   if r(40,447,111,36){self.import(hwnd,false,false);return;}if r(156,447,112,36){self.import(hwnd,true,false);return;}if r(40,488,228,28){let name=self.pack().name.clone();self.refresh_catalog(&name);self.status="КАТАЛОГ ОБНОВЛЁН".into();return;}
   for(i,t)in STYLES.iter().enumerate(){if r(40+(i%2)as i32*115,558+(i/2)as i32*35,109,31){self.draft.shape=t.to_string();self.draft.overrides.clear();return;}}
   for i in 0..6{if r(40+i as i32*37,660,31,31){self.color(COLORS[i]);return;}}
   if r(40,698,148,30){self.hex_edit=true;self.hex="#".into();return;}if r(195,698,73,30){self.accept_hex();return;}
   if self.select_card(x,y){return;}if r(800,319,128,34){self.cycle();return;}if r(934,319,152,34){self.import(hwnd,false,true);return;}
   if r(872,618,214,31){self.draft.trail_enabled=!self.draft.trail_enabled;return;}if r(872,656,214,31){self.draft.suspend_fullscreen=!self.draft.suspend_fullscreen;return;}if r(609,696,204,30){self.draft.click_pulse=!self.draft.click_pulse;return;}
   if r(24,766,260,49){if let Err(e)=self.reset(true){self.error(hwnd,e);}return;}if r(752,770,109,41){PostMessageW(hwnd,WM_APP+11,0,0);return;}if r(872,766,214,49){self.status="ПРИМЕНЕНИЕ…".into();if let Err(e)=self.apply(){self.error(hwnd,e);}return;}
 }}

 fn update_label(&self)->String{match &self.update_state{UpdateState::Idle=>"↻  Проверить обновления".into(),UpdateState::Checking=>"Проверяю GitHub…".into(),UpdateState::Current=>"✓  Последняя версия".into(),UpdateState::Available(r)=>format!("↑  Установить {}",r.version),UpdateState::Downloading=>"Скачиваю обновление…".into(),UpdateState::Error=>"↻  Повторить проверку".into()}}
 unsafe fn update_click(&mut self,hwnd:HWND){unsafe{
    if matches!(self.update_state,UpdateState::Checking|UpdateState::Downloading){return;}
    let(tx,rx)=std::sync::mpsc::channel();self.update_rx=Some(rx);
    if let UpdateState::Available(release)=self.update_state.clone(){self.update_state=UpdateState::Downloading;self.status="СКАЧИВАЮ И ПРОВЕРЯЮ SHA-256".into();std::thread::spawn(move||{let r=crate::updater::prepare(release,crate::updater::VERSION).map_err(|e|e.to_string());let _=tx.send(UpdateMsg::Prepared(r));});}
    else{self.update_state=UpdateState::Checking;self.status="ПРОВЕРКА ВЕРСИИ GITHUB".into();std::thread::spawn(move||{let r=crate::updater::check(crate::updater::VERSION).map_err(|e|e.to_string());let _=tx.send(UpdateMsg::Checked(r));});}
    InvalidateRect(hwnd,null(),0);
 }}
 unsafe fn poll_update(&mut self,hwnd:HWND){unsafe{
    let message=self.update_rx.as_ref().and_then(|r|r.try_recv().ok());let Some(message)=message else{return;};self.update_rx=None;
    match message{
        UpdateMsg::Checked(Ok(Some(r)))=>{self.status=format!("ДОСТУПНА ВЕРСИЯ {}",r.version);self.update_state=UpdateState::Available(r);}
        UpdateMsg::Checked(Ok(None))=>{self.status="СТОИТ ПОСЛЕДНЯЯ ВЕРСИЯ".into();self.update_state=UpdateState::Current;}
        UpdateMsg::Checked(Err(e))|UpdateMsg::Prepared(Err(e))=>{self.status="ОБНОВЛЕНИЕ НЕ УДАЛОСЬ".into();self.update_state=UpdateState::Error;MessageBoxW(hwnd,wide(&e).as_ptr(),wide("CursorFlux — обновление").as_ptr(),MB_OK|MB_ICONWARNING);}
        UpdateMsg::Prepared(Ok(path))=>match crate::updater::launch_installer(&path){Ok(())=>{self.status="ПЕРЕЗАПУСК ДЛЯ ОБНОВЛЕНИЯ".into();self.force_restore=true;PostMessageW(hwnd,WM_APP+11,0,0);},Err(e)=>{self.update_state=UpdateState::Error;self.error(hwnd,e);}},
    }let _=std::fs::write(model::app_dir().join("update-status.txt"),format!("{} | {:?}",self.status,self.update_state));InvalidateRect(hwnd,null(),0);
 }}

 unsafe fn error(&mut self,hwnd:HWND,e:Box<dyn std::error::Error+Send+Sync>){unsafe{self.status="ОШИБКА — ПРОВЕРЬ НАСТРОЙКИ".into();MessageBoxW(hwnd,wide(&e.to_string()).as_ptr(),wide("CursorFlux").as_ptr(),MB_OK|MB_ICONWARNING);}}
 unsafe fn import(&mut self,hwnd:HWND,folder:bool,merge:bool){unsafe{
    let chosen=if folder{pick_folder(hwnd)}else{pick_file(hwnd)};let Some(p)=chosen else{return;};let base=if merge{Some(self.pack().clone())}else{None};
    match model::import(&p,ROLES[self.role].key,base.as_ref()){Ok(pack)=>{let n=pack.name.clone();self.refresh_catalog(&n);self.select_pack(self.packs.iter().position(|p|p.name==n).unwrap_or(0));self.status=format!("ИМПОРТИРОВАНО: {}",pack.paths.len());},Err(e)=>self.error(hwnd,e)}
 }}
}
fn anim_step(path:&std::path::Path,phase:f32)->u32{
 if !path.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("ani")){return 0;}
 thread_local!{static COUNTS:RefCell<std::collections::BTreeMap<PathBuf,u32>>=const{RefCell::new(std::collections::BTreeMap::new())};}
 let n=COUNTS.with(|c|{let mut map=c.borrow_mut();if let Some(n)=map.get(path){return *n;}use std::io::Read;let mut data=Vec::new();if let Ok(f)=std::fs::File::open(path){let _=f.take(64*1024).read_to_end(&mut data);}let n=data.windows(4).position(|w|w==b"anih").and_then(|i|data.get(i+16..i+20)).and_then(|v|v.try_into().ok()).map(u32::from_le_bytes).unwrap_or(1).clamp(1,360);if map.len()>128{map.clear();}map.insert(path.to_owned(),n);n});
 ((phase.max(0.)/12.)as u32)%n
}

fn fmt_hex(s:&Settings)->String{let [r,g,b]=s.rgb();format!("#{r:02X}{g:02X}{b:02X}")}
unsafe fn pick_file(hwnd:HWND)->Option<PathBuf>{unsafe{
 let mut buffer=[0u16;32768];let mut filter:Vec<u16>="Курсоры и ZIP\0*.cur;*.ani;*.zip\0Курсоры\0*.cur;*.ani\0\0".encode_utf16().collect();let mut ofn:OPENFILENAMEW=zeroed();ofn.lStructSize=size_of::<OPENFILENAMEW>()as u32;ofn.hwndOwner=hwnd;ofn.lpstrFilter=filter.as_mut_ptr();ofn.lpstrFile=buffer.as_mut_ptr();ofn.nMaxFile=buffer.len()as u32;ofn.Flags=OFN_FILEMUSTEXIST|OFN_PATHMUSTEXIST|OFN_NOCHANGEDIR;if GetOpenFileNameW(&mut ofn)==0{return None;}let n=buffer.iter().position(|&x|x==0).unwrap_or(buffer.len());Some(PathBuf::from(String::from_utf16_lossy(&buffer[..n])))
}}
unsafe fn pick_folder(hwnd:HWND)->Option<PathBuf>{unsafe{
 let mut display=[0u16;260];let title=wide("Выбери папку с курсорами");let mut b:BROWSEINFOW=zeroed();b.hwndOwner=hwnd;b.pszDisplayName=display.as_mut_ptr();b.lpszTitle=title.as_ptr();b.ulFlags=BIF_RETURNONLYFSDIRS|BIF_NEWDIALOGSTYLE;let item=SHBrowseForFolderW(&b);if item.is_null(){return None;}let mut out=[0u16;32768];let ok=SHGetPathFromIDListW(item,out.as_mut_ptr());CoTaskMemFree(item.cast());if ok==0{return None;}let n=out.iter().position(|&x|x==0).unwrap_or(out.len());Some(PathBuf::from(String::from_utf16_lossy(&out[..n])))
}}
thread_local!{static STATE:RefCell<Option<Studio>>=const{RefCell::new(None)};}
fn point(lp:LPARAM)->(i32,i32){(lp as u16 as i16 as i32,((lp>>16)as u16)as i16 as i32)}
unsafe extern "system" fn wnd(hwnd:HWND,msg:u32,wp:WPARAM,lp:LPARAM)->LRESULT{unsafe{
 if msg==WM_NCHITTEST{let (x,y)=point(lp);let mut pt=POINT{x,y};ScreenToClient(hwnd,&mut pt);if pt.y>=0&&pt.y<62&&pt.x<570{return HTCAPTION as LRESULT;}return HTCLIENT as LRESULT;}
 if msg==WM_ERASEBKGND{return 1;}
 let handled=STATE.with(|state|{
  let Ok(mut cell)=state.try_borrow_mut()else{return None;};let Some(s)=cell.as_mut()else{return None;};
  match msg{
    WM_PAINT=>{s.render(hwnd);Some(0)},
    WM_TIMER=>{s.poll_update(hwnd);if !s.settings_page&&!s.dragging&&IsWindowVisible(hwnd)!=0&&IsIconic(hwnd)==0{InvalidateRect(hwnd,&PREVIEW.rect(),0);}Some(0)},
    WM_ENTERSIZEMOVE=>{s.dragging=true;Some(0)},WM_EXITSIZEMOVE=>{s.dragging=false;InvalidateRect(hwnd,null(),0);Some(0)},
    WM_LBUTTONDOWN=>{let (x,y)=point(lp);s.click(hwnd,x,y);InvalidateRect(hwnd,null(),0);Some(0)},
    WM_LBUTTONDBLCLK=>{let (x,y)=point(lp);if s.select_card(x,y){s.cycle();InvalidateRect(hwnd,null(),0);}Some(0)},
    WM_LBUTTONUP=>{if s.slider.take().is_some(){ReleaseCapture();}Some(0)},
    WM_MOUSEMOVE=>{let (x,y)=point(lp);if let Some(i)=s.slider{s.slide(i,x);InvalidateRect(hwnd,null(),0);}else{let old=s.hover;s.hover=(x,y);if hover_id(old.0,old.1)!=hover_id(x,y){InvalidateRect(hwnd,null(),0);}}Some(0)},
    WM_MOUSEWHEEL=>{let (x,y)=point(lp);let mut pt=POINT{x,y};ScreenToClient(hwnd,&mut pt);if R(40,275,228,163).hit(pt.x,pt.y){let delta=((wp>>16)as u16)as i16;let max=s.packs.len().saturating_sub(7);s.scroll=if delta>0{s.scroll.saturating_sub(2)}else{(s.scroll+2).min(max)};InvalidateRect(hwnd,null(),0);}Some(0)},
    WM_CHAR=>{if s.hex_edit{let c=char::from_u32(wp as u32).unwrap_or('\0');if c=='\u{8}'{if s.hex.len()>1{s.hex.pop();}}else if c=='\r'||c=='\n'{s.accept_hex();}else if c.is_ascii_hexdigit()&&s.hex.len()<7{s.hex.push(c.to_ascii_uppercase());}InvalidateRect(hwnd,null(),0);}Some(0)},
    WM_CLOSE=>{ShowWindow(hwnd,SW_HIDE);Some(0)},
    TRAY_MSG=>{let event=lp as u32;if event==WM_LBUTTONDBLCLK||event==WM_LBUTTONUP{ShowWindow(hwnd,SW_RESTORE);SetForegroundWindow(hwnd);}else if event==WM_RBUTTONUP{
       let menu=CreatePopupMenu();AppendMenuW(menu,MF_STRING,CMD_SHOW,wide("Открыть CursorFlux").as_ptr());AppendMenuW(menu,MF_STRING,CMD_RESET,wide("Вернуть системный курсор").as_ptr());AppendMenuW(menu,MF_SEPARATOR,0,null());AppendMenuW(menu,MF_STRING,CMD_EXIT,wide("Выйти").as_ptr());let mut p:POINT=zeroed();GetCursorPos(&mut p);SetForegroundWindow(hwnd);let choice=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,hwnd,null());DestroyMenu(menu);if choice==CMD_SHOW as i32{ShowWindow(hwnd,SW_RESTORE);SetForegroundWindow(hwnd);}else if choice==CMD_RESET as i32{if let Err(e)=s.reset(true){s.error(hwnd,e);}InvalidateRect(hwnd,null(),0);}else if choice==CMD_EXIT as i32{PostMessageW(hwnd,WM_APP+11,0,0);}
    }Some(0)},
    WM_DESTROY=>{KillTimer(hwnd,TIMER_PREVIEW);Shell_NotifyIconW(NIM_DELETE,&s.tray);s.finish_exit();PostQuitMessage(0);Some(0)},
    _ if msg==WM_APP+11=>{KillTimer(hwnd,TIMER_PREVIEW);Shell_NotifyIconW(NIM_DELETE,&s.tray);s.finish_exit();DestroyWindow(hwnd);PostQuitMessage(0);Some(0)},
    _ if msg==WM_APP+12=>{ShowWindow(hwnd,SW_RESTORE);SetForegroundWindow(hwnd);Some(0)},
    _=>None,
  }
 });
 handled.unwrap_or_else(||DefWindowProcW(hwnd,msg,wp,lp))
}}
pub fn run(background:bool)->Res<()>{
 unsafe{
  let _=CoInitializeEx(null(),COINIT_APARTMENTTHREADED as u32);
  let name=wide("CursorFluxNativeStudio");let instance=GetModuleHandleW(null());
  let existing=FindWindowW(name.as_ptr(),null());
  if !existing.is_null(){PostMessageW(existing,WM_APP+12,0,0);CoUninitialize();return Ok(());}
  let mut wc:WNDCLASSW=zeroed();wc.style=CS_DBLCLKS|CS_DROPSHADOW;wc.lpfnWndProc=Some(wnd);wc.hInstance=instance;wc.lpszClassName=name.as_ptr();wc.hCursor=LoadCursorW(null_mut(),IDC_ARROW);wc.hIcon=LoadImageW(null_mut(),pathwide(&model::app_dir().join("CursorFlux.ico")).as_ptr(),IMAGE_ICON,32,32,LR_LOADFROMFILE)as HICON;if wc.hIcon.is_null(){wc.hIcon=LoadIconW(null_mut(),IDI_APPLICATION);}RegisterClassW(&wc);
  let settings=Settings::load();let desired=settings.enabled;
  STATE.with(|slot|*slot.borrow_mut()=Some(Studio::new(settings,false)));
  let x=(GetSystemMetrics(SM_CXSCREEN)-W)/2;let y=(GetSystemMetrics(SM_CYSCREEN)-H)/2;
  let hwnd=CreateWindowExW(WS_EX_APPWINDOW,name.as_ptr(),wide("CursorFlux — Rust Studio").as_ptr(),WS_POPUP|WS_SYSMENU|WS_MINIMIZEBOX,x,y,W,H,null_mut(),null_mut(),instance,null());
  if hwnd.is_null(){return Err(io::Error::last_os_error().into());}
  let round=CreateRoundRectRgn(0,0,W+1,H+1,19,19);if SetWindowRgn(hwnd,round,1)==0{DeleteObject(round);}
  let dv=2i32;DwmSetWindowAttribute(hwnd,33,(&dv as *const i32).cast(),4);
  STATE.with(|v|{let mut b=v.borrow_mut();let s=b.as_mut().unwrap();let mut icon:NOTIFYICONDATAW=zeroed();icon.cbSize=size_of::<NOTIFYICONDATAW>()as u32;icon.hWnd=hwnd;icon.uID=1;icon.uFlags=NIF_ICON|NIF_MESSAGE|NIF_TIP;icon.uCallbackMessage=TRAY_MSG;icon.hIcon=wc.hIcon;let tip=wide("CursorFlux Rust · Настройки");icon.szTip[..tip.len()].copy_from_slice(&tip);Shell_NotifyIconW(NIM_ADD,&icon);s.tray=icon;if desired{if let Err(e)=s.apply(){s.error(hwnd,e);}}});
  SetTimer(hwnd,TIMER_PREVIEW,33,None);if !background{ShowWindow(hwnd,SW_SHOW);UpdateWindow(hwnd);}
  let mut msg:MSG=zeroed();while GetMessageW(&mut msg,null_mut(),0,0)>0{TranslateMessage(&msg);DispatchMessageW(&msg);}
  STATE.with(|slot|{if let Some(mut s)=slot.borrow_mut().take(){s.finish_exit();}});CoUninitialize();Ok(())
 }
}
pub fn quit(){unsafe{let h=FindWindowW(wide("CursorFluxNativeStudio").as_ptr(),null());if !h.is_null(){PostMessageW(h,WM_APP+11,0,0);}}}
pub fn preview_file(path:&std::path::Path)->Res<()>{
 unsafe{let screen=GetDC(null_mut());let buffer=BackBuffer::new(screen);ReleaseDC(null_mut(),screen);let mut ui=Studio::new(Settings::default(),false);let mode=std::env::var("CURSORFLUX_PREVIEW_MODE").unwrap_or_default();if mode=="system"{ui.select_pack(2);ui.role=2;}else if mode=="settings"{ui.settings_page=true;}let c=Canvas{dc:buffer.dc};ui.draw_all(&c);
  let mut info:BITMAPINFO=zeroed();info.bmiHeader.biSize=size_of::<BITMAPINFOHEADER>()as u32;info.bmiHeader.biWidth=W;info.bmiHeader.biHeight=H;info.bmiHeader.biPlanes=1;info.bmiHeader.biBitCount=32;info.bmiHeader.biCompression=BI_RGB;
  let mut pix=vec![0u8;(W*H*4)as usize];let screen=GetDC(null_mut());SelectObject(buffer.dc,buffer.old);let rows=GetDIBits(screen,buffer.bmp,0,H as u32,pix.as_mut_ptr().cast(),&mut info,DIB_RGB_COLORS);SelectObject(buffer.dc,buffer.bmp);ReleaseDC(null_mut(),screen);if rows==0{return Err("Preview image read failed".into());}
  let mut bmp=Vec::with_capacity(54+pix.len());bmp.extend(b"BM");bmp.extend(((54+pix.len())as u32).to_le_bytes());bmp.extend([0u8;4]);bmp.extend(54u32.to_le_bytes());for x in [40u32,W as u32,H as u32]{bmp.extend(x.to_le_bytes());}bmp.extend(1u16.to_le_bytes());bmp.extend(32u16.to_le_bytes());for x in [0u32,(W*H*4)as u32,0,0,0,0]{bmp.extend(x.to_le_bytes());}bmp.extend(pix);std::fs::write(path,bmp)?;drop(ui);Ok(())
 }
}

