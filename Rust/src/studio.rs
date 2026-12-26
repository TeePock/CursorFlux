use crate::{model::{self,Settings,Pack,ROLES,STYLES,Res,wide,pathwide},art,overlay::{Config,Engine}};
use std::{cell::RefCell,ptr::{null,null_mut},mem::{size_of,zeroed},path::PathBuf,time::Instant,io};
use windows_sys::Win32::{Foundation::*,Graphics::{Gdi::*,Dwm::DwmSetWindowAttribute},UI::{WindowsAndMessaging::*,Input::KeyboardAndMouse::*,Shell::*,Controls::Dialogs::*},System::{LibraryLoader::GetModuleHandleW,Com::{CoInitializeEx,CoUninitialize,CoTaskMemFree,COINIT_APARTMENTTHREADED}}};
const W:i32=1110;const H:i32=840;const BG:u32=rgb(15,18,24);const PANEL:u32=rgb(23,28,37);const TILE:u32=rgb(31,37,48);const STROKE:u32=rgb(47,59,73);const TEXT:u32=rgb(234,239,247);const MUTED:u32=rgb(150,163,183);const ACC:u32=rgb(72,224,208);const SELECT:u32=rgb(30,58,61);
const TRAY_MSG:u32=WM_APP+10;const CMD_SHOW:usize=1;const CMD_RESET:usize=2;const CMD_EXIT:usize=3;
const TIMER_PREVIEW:usize=7;
const COLORS:[[u8;3];6]=[[46,216,203],[92,162,255],[174,132,255],[244,205,127],[255,97,128],[255,255,255]];
const fn rgb(r:u8,g:u8,b:u8)->u32{r as u32|(g as u32)<<8|(b as u32)<<16}
#[derive(Clone,Copy)]struct R(i32,i32,i32,i32);
impl R {fn rect(self)->RECT{RECT{left:self.0,top:self.1,right:self.0+self.2,bottom:self.1+self.3}}fn hit(self,x:i32,y:i32)->bool{x>=self.0&&x<self.0+self.2&&y>=self.1&&y<self.1+self.3}}
const PREVIEW:R=R(642,425,427,62);
const SLIDER_SIZE:R=R(426,573,123,24);const SLIDER_SMOOTH:R=R(690,573,123,24);
const SLIDER_LENGTH:R=R(426,613,123,24);const SLIDER_WIDTH:R=R(690,613,123,24);
const SLIDER_RESPONSE:R=R(426,651,123,24);
struct Canvas{dc:HDC}
impl Canvas{
 unsafe fn fill(&self,r:R,c:u32){unsafe{let b=CreateSolidBrush(c);FillRect(self.dc,&r.rect(),b);DeleteObject(b);}}
 unsafe fn round(&self,r:R,rad:i32,c:u32,edge:u32){unsafe{let b=CreateSolidBrush(c);let p=CreatePen(PS_SOLID,1,edge);let ob=SelectObject(self.dc,b);let op=SelectObject(self.dc,p);RoundRect(self.dc,r.0,r.1,r.0+r.2,r.1+r.3,rad,rad);SelectObject(self.dc,ob);SelectObject(self.dc,op);DeleteObject(b);DeleteObject(p);}}
 unsafe fn line(&self,x:i32,y:i32,x2:i32,y2:i32,c:u32,w:i32){unsafe{let p=CreatePen(PS_SOLID,w,c);let old=SelectObject(self.dc,p);MoveToEx(self.dc,x,y,null_mut());LineTo(self.dc,x2,y2);SelectObject(self.dc,old);DeleteObject(p);}}
 unsafe fn ellipse(&self,r:R,c:u32,edge:u32){unsafe{let b=CreateSolidBrush(c);let p=CreatePen(PS_SOLID,1,edge);let ob=SelectObject(self.dc,b);let op=SelectObject(self.dc,p);Ellipse(self.dc,r.0,r.1,r.0+r.2,r.1+r.3);SelectObject(self.dc,ob);SelectObject(self.dc,op);DeleteObject(b);DeleteObject(p);}}
 unsafe fn text(&self,r:R,s:&str,size:i32,color:u32,bold:bool,align:u32){unsafe{
    let name=wide("Segoe UI");let font=CreateFontW(-size,0,0,0,if bold{600}else{400},0,0,0,DEFAULT_CHARSET as u32,OUT_DEFAULT_PRECIS as u32,CLIP_DEFAULT_PRECIS as u32,CLEARTYPE_QUALITY as u32,DEFAULT_PITCH as u32,name.as_ptr());
    let old=SelectObject(self.dc,font);SetBkMode(self.dc,TRANSPARENT as i32);SetTextColor(self.dc,color);let t=wide(s);let mut rect=r.rect();DrawTextW(self.dc,t.as_ptr(),t.len()as i32-1,&mut rect,DT_SINGLELINE|DT_VCENTER|DT_END_ELLIPSIS|align);SelectObject(self.dc,old);DeleteObject(font);
 }}
 unsafe fn button(&self,r:R,s:&str,selected:bool,primary:bool,hover:bool){unsafe{
    let c=if primary{ACC}else if selected{SELECT}else if hover{rgb(39,47,61)}else{TILE};let edge=if selected{ACC}else if primary{ACC}else{STROKE};self.round(r,11,c,edge);self.text(r,s,14,if primary{BG}else{TEXT},true,DT_CENTER);
 }}
 unsafe fn glyph(&self,r:R,s:&Settings,pack:&Pack,key:&str,phase:f32,bg:u32){unsafe{
    if let Some(path)=pack.paths.get(key).filter(|p|p.is_file()){let h=LoadCursorFromFileW(pathwide(path).as_ptr());if !h.is_null(){DrawIconEx(self.dc,r.0,r.1,h,r.2,r.3,0,null_mut(),DI_NORMAL);DestroyCursor(h);return;}}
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
struct Studio {
 settings:Settings,draft:Settings,packs:Vec<Pack>,chosen:usize,role:usize,scroll:usize,status:String,engine:Engine,
 active:bool,hover:(i32,i32),slider:Option<u8>,dragging:bool,hex:String,hex_edit:bool,clock:Instant,memory:Option<BackBuffer>,tray:NOTIFYICONDATAW,
}
struct BackBuffer{dc:HDC,bmp:HBITMAP,old:HGDIOBJ}
impl BackBuffer{unsafe fn new(screen:HDC)->Self{unsafe{let dc=CreateCompatibleDC(screen);let bmp=CreateCompatibleBitmap(screen,W,H);let old=SelectObject(dc,bmp);Self{dc,bmp,old}}}}
impl Drop for BackBuffer{fn drop(&mut self){unsafe{SelectObject(self.dc,self.old);DeleteObject(self.bmp);DeleteDC(self.dc);}}}
impl Studio{
 fn new(s:Settings,active:bool)->Self{let packs=model::catalog();let chosen=packs.iter().position(|p|p.name==s.pack_name).unwrap_or(0);let hex=fmt_hex(&s);let engine=Engine::start(Config::from(&s,active),false);Self{settings:s.clone(),draft:s,packs,chosen,role:0,scroll:0,status:if active{"СХЕМА ПРИМЕНЕНА".into()}else{"ГОТОВ К НАСТРОЙКЕ".into()},engine,active,hover:(-1,-1),slider:None,dragging:false,hex,hex_edit:false,clock:Instant::now(),memory:None,tray:unsafe{zeroed()}}}
 fn pack(&self)->&Pack{&self.packs[self.chosen]}
 fn select_pack(&mut self,i:usize){if i>=self.packs.len(){return;}self.chosen=i;self.draft.pack_name=self.pack().name.clone();if matches!(self.pack().name.as_str(),"ION"|"ORBIT"){self.draft.scheme=self.pack().name.clone();self.draft.trail_enabled=true;}else{self.draft.scheme="SYSTEM".into();self.draft.trail_enabled=false;}self.status="НАСТРОЙ КУРСОР И ПРИМЕНИ".into();}
 fn cycle(&mut self){let k=ROLES[self.role].key;if self.pack().paths.contains_key(k){self.status="У ФАЙЛА СВОЯ ФОРМА".into();return;}let i=STYLES.iter().position(|s|*s==self.draft.style(k)).unwrap_or(0);self.draft.overrides.insert(k.into(),STYLES[(i+1)%4].into());}
 fn refresh_catalog(&mut self,name:&str){self.packs=model::catalog();self.chosen=self.packs.iter().position(|p|p.name==name).unwrap_or(0);self.scroll=self.chosen.saturating_sub(4);}
 fn apply(&mut self)->Res<()>{let p=self.pack().clone();self.engine.update(&self.settings,false);match model::apply(&self.draft,&p){Ok(_)=>{self.settings=self.draft.clone();self.settings.enabled=true;self.settings.save()?;self.active=true;self.engine.update(&self.settings,true);self.status="СХЕМА ПРИМЕНЕНА".into();Ok(())},Err(e)=>{self.active=false;self.engine.update(&self.settings,false);Err(e)}}}
 fn reset(&mut self,persist:bool)->Res<()>{self.engine.update(&self.settings,false);model::restore()?;self.active=false;if persist{self.settings.enabled=false;self.settings.save()?;}self.status="СИСТЕМНЫЙ КУРСОР ВОССТАНОВЛЕН".into();Ok(())}
 fn color(&mut self,c:[u8;3]){self.draft.accent=(0xff000000u32|((c[0]as u32)<<16)|((c[1]as u32)<<8)|c[2]as u32)as i32;self.hex=fmt_hex(&self.draft);self.hex_edit=false;}
 fn accept_hex(&mut self){let h=self.hex.trim_start_matches('#');if h.len()==6{if let Ok(v)=u32::from_str_radix(h,16){self.color([(v>>16)as u8,(v>>8)as u8,v as u8]);return;}}self.status="ЦВЕТ: ВПИШИ 6 ЗНАКОВ HEX".into();}
 unsafe fn render(&mut self,hwnd:HWND){unsafe{
    let mut ps:PAINTSTRUCT=zeroed();let dc=BeginPaint(hwnd,&mut ps);
    if self.memory.is_none(){self.memory=Some(BackBuffer::new(dc));}
    let c=Canvas{dc:self.memory.as_ref().unwrap().dc};
    let rc=ps.rcPaint;
    if rc.left>=PREVIEW.0&&rc.top>=PREVIEW.1&&rc.right<=PREVIEW.0+PREVIEW.2&&rc.bottom<=PREVIEW.1+PREVIEW.3{self.draw_preview(&c);}else{self.draw_all(&c);}
    BitBlt(dc,rc.left,rc.top,rc.right-rc.left,rc.bottom-rc.top,c.dc,rc.left,rc.top,SRCCOPY);EndPaint(hwnd,&ps);
 }}
 unsafe fn draw_all(&self,c:&Canvas){unsafe{
    c.fill(R(0,0,W,H),BG);c.round(R(0,0,W,H),19,BG,STROKE);c.ellipse(R(22,12,23,23),SELECT,ACC);c.text(R(24,11,20,25),"➤",14,ACC,true,DT_CENTER);c.text(R(54,4,126,39),"CursorFlux",17,TEXT,true,DT_LEFT);c.text(R(184,4,180,39),"RUST NATIVE  /  4.0",12,ACC,false,DT_LEFT);
    c.button(R(1015,8,39,34),"—",false,false,R(1015,8,39,34).hit(self.hover.0,self.hover.1));c.button(R(1060,8,39,34),"×",false,false,R(1060,8,39,34).hit(self.hover.0,self.hover.1));
    c.text(R(25,61,618,49),"Студия курсоров",33,TEXT,true,DT_LEFT);c.text(R(27,109,690,30),"Выбери набор, настрой движение и нажми «Применить».",14,MUTED,false,DT_LEFT);
    c.text(R(717,70,366,29),&self.status,13,ACC,true,DT_RIGHT);
    c.round(R(24,152,300,582),17,PANEL,STROKE);c.round(R(340,152,746,582),17,PANEL,STROKE);
    c.text(R(41,166,260,28),"БИБЛИОТЕКА",16,MUTED,true,DT_LEFT);
    let list=R(40,200,268,163);for row in 0..5{let i=self.scroll+row;if i>=self.packs.len(){break;}let y=list.1+row as i32*32;let rect=R(list.0,y,list.2-12,30);let active=i==self.chosen;c.round(rect,9,if active{SELECT}else{rgb(25,31,42)},if active{ACC}else{rgb(25,31,42)});let p=&self.packs[i];let dot=if p.name=="ION"{ACC}else if p.name=="ORBIT"{rgb(244,205,127)}else{MUTED};c.ellipse(R(rect.0+9,y+12,7,7),dot,dot);c.text(R(rect.0+23,y,rect.2-92,30),&p.name,13,if active{ACC}else{TEXT},true,DT_LEFT);c.text(R(rect.0+rect.2-65,y,59,30),&p.kind,10,MUTED,false,DT_RIGHT);}
    if self.packs.len()>5{let max=self.packs.len()-5;let h=(163*5/self.packs.len()).max(24)as i32;let y=200+((163-h)as usize*self.scroll/max)as i32;c.round(R(303,200,4,163),4,STROKE,STROKE);c.round(R(302,y,6,h),6,MUTED,MUTED);}
    for (r,t) in [(R(40,378,170,38),"+ Импорт"),(R(216,378,92,38),"Папка"),(R(40,423,268,35),"Обновить установленные")]{c.button(r,t,false,false,r.hit(self.hover.0,self.hover.1));}
    c.text(R(40,470,260,22),"ФОРМА",15,MUTED,true,DT_LEFT);
    for (i,t) in STYLES.iter().enumerate(){let r=R(40+(i%2)as i32*136,500+(i/2)as i32*39,130,34);c.button(r,t,self.draft.shape==*t,false,r.hit(self.hover.0,self.hover.1));}
    c.text(R(40,586,260,21),"ЦВЕТ",15,MUTED,true,DT_LEFT);
    for i in 0..6{let color=COLORS[i];let r=R(40+i as i32*45,615,39,34);c.round(r,9,if self.draft.rgb()==color{SELECT}else{TILE},if self.draft.rgb()==color{ACC}else{STROKE});let k=rgb(color[0],color[1],color[2]);c.ellipse(R(r.0+9,r.1+6,21,21),k,MUTED);}
    c.text(R(40,663,40,31),"HEX",13,MUTED,true,DT_LEFT);c.round(R(83,663,134,31),7,TILE,if self.hex_edit{ACC}else{STROKE});c.text(R(92,663,123,31),&self.hex,15,TEXT,false,DT_LEFT);c.button(R(230,663,78,31),"OK",false,false,false);
    c.text(R(357,164,373,38),"ПОЛНЫЙ НАБОР",22,TEXT,true,DT_LEFT);c.text(R(850,171,214,29),&self.pack().name.to_uppercase(),13,ACC,true,DT_RIGHT);
    c.text(R(357,199,704,26),&format!("Выбран: {}  ·  {}  ·  {}/17",ROLES[self.role].label,ROLES[self.role].hint,self.role+1),13,MUTED,false,DT_LEFT);
    for (i,r) in ROLES.iter().enumerate(){let x=357+(i%5)as i32*143;let y=230+(i/5)as i32*65;let rect=R(x,y,135,58);let active=i==self.role;let bg=if active{SELECT}else{TILE};c.round(rect,10,bg,if active{ACC}else{STROKE});c.glyph(R(x+9,y+9,40,40),&self.draft,self.pack(),r.key,0.,bg);c.text(R(x+50,y+5,84,24),r.label,13,TEXT,true,DT_LEFT);c.text(R(x+50,y+29,83,20),if self.pack().paths.contains_key(r.key){"Файл"}else{self.draft.style(r.key)},12,MUTED,false,DT_LEFT);}
    self.draw_preview(c);
    c.button(R(357,497,229,36),"Форма выбранного",false,false,false);c.button(R(593,497,237,36),"Импорт в выбранный",false,false,false);c.text(R(844,497,223,36),"Двойной клик: смена формы",11,MUTED,false,DT_LEFT);
    c.text(R(357,540,710,24),"РАЗМЕР И ДВИЖЕНИЕ",15,MUTED,true,DT_LEFT);
    c.slider(SLIDER_SIZE,"Размер",self.draft.pointer_size as f32,12.,26.,&format!("{} px",self.draft.pointer_size));
    c.slider(SLIDER_SMOOTH,"Плавность",self.draft.smoothness as f32,1.,4.,&format!("{}/4",self.draft.smoothness));
    c.slider(SLIDER_LENGTH,"След, мс",self.draft.trail_milliseconds as f32,70.,330.,&self.draft.trail_milliseconds.to_string());
    c.slider(SLIDER_WIDTH,"Толщина",self.draft.trail_width,1.2,5.,&format!("{:.1}",self.draft.trail_width));
    c.slider(SLIDER_RESPONSE,"ORBIT, мс",self.draft.orbit_response as f32,12.,65.,&self.draft.orbit_response.to_string());
    c.button(R(875,570,194,30),if self.draft.trail_enabled{"Эффект: вкл"}else{"Эффект: выкл"},self.draft.trail_enabled,false,false);
    c.button(R(875,609,194,30),if self.draft.suspend_fullscreen{"Пауза в играх: вкл"}else{"Пауза в играх: выкл"},self.draft.suspend_fullscreen,false,false);
    c.button(R(615,650,198,30),if self.draft.click_pulse{"Пульс ORBIT: вкл"}else{"Пульс ORBIT: выкл"},self.draft.click_pulse,false,false);
    c.text(R(357,692,710,27),"ION — плавный след  •  ORBIT — быстрое инерционное кольцо и пульс по клику",12,MUTED,false,DT_LEFT);
    c.button(R(24,755,300,53),"Вернуть системный курсор",false,false,false);c.text(R(340,755,340,50),"Закрытие окна — в трей.",14,MUTED,false,DT_LEFT);
    c.button(R(697,761,130,41),"Выйти",false,false,false);c.button(R(843,755,243,53),"ПРИМЕНИТЬ",false,true,false);
 }}
 unsafe fn draw_preview(&self,c:&Canvas){unsafe{
    c.round(PREVIEW,12,rgb(13,18,26),rgb(52,69,82));c.text(R(655,430,119,20),"ЖИВОЕ ПРЕВЬЮ",11,MUTED,true,DT_LEFT);
    c.text(R(655,451,119,23),if self.draft.scheme=="ORBIT"{"инерция и пульс"}else if self.draft.scheme=="ION"{"плавный след"}else{"схема Windows"},11,TEXT,false,DT_LEFT);
    let saved=SaveDC(c.dc);IntersectClipRect(c.dc,PREVIEW.0+2,PREVIEW.1+2,PREVIEW.0+PREVIEW.2-2,PREVIEW.1+PREVIEW.3-2);let t=self.clock.elapsed().as_secs_f32();let center=915.;let pos=|n:f32|(center+105.*(n*1.6).sin(),456.+10.*(n*3.2).sin());let (x,y)=pos(t);
    if self.draft.trail_enabled&&self.draft.scheme=="ORBIT"{let (rx,ry)=pos(t-self.draft.orbit_response as f32/1000.);let pulse=if self.draft.click_pulse{((t%2.1)*12.).sin().max(0.)*4.5*(1.-((t%2.1)/0.28).min(1.))}else{0.};let r=8.+self.draft.pointer_size as f32*0.36+pulse;let color=self.draft.rgb();let old=SelectObject(c.dc,GetStockObject(NULL_BRUSH));let pen=CreatePen(PS_SOLID,1,rgb(color[0]/2,color[1]/2,color[2]/2));let oldp=SelectObject(c.dc,pen);Ellipse(c.dc,(rx-r)as i32,(ry-r)as i32,(rx+r)as i32,(ry+r)as i32);SelectObject(c.dc,old);SelectObject(c.dc,oldp);DeleteObject(pen);}
    else if self.draft.trail_enabled&&self.draft.scheme=="ION"{let color=self.draft.rgb();for i in 0..15{let (ax,ay)=pos(t-(15-i)as f32*0.022);let (bx,by)=pos(t-(14-i)as f32*0.022);let v=(i as f32+1.)/15.;c.line(ax as i32,ay as i32,bx as i32,by as i32,rgb((color[0]as f32*v)as u8,(color[1]as f32*v)as u8,(color[2]as f32*v)as u8),1.max((self.draft.trail_width*v)as i32));}}
    let (hx,hy)=art::hot("Arrow",32,&self.draft);c.glyph(R(x as i32-hx as i32,y as i32-hy as i32,32,32),&self.draft,self.pack(),"Arrow",0.,rgb(13,18,26));RestoreDC(c.dc,saved);
 }}
 fn slider_at(&self,x:i32,y:i32)->Option<u8>{[SLIDER_SIZE,SLIDER_SMOOTH,SLIDER_LENGTH,SLIDER_WIDTH,SLIDER_RESPONSE].iter().position(|r|r.hit(x,y)).map(|i|i as u8)}
 fn slide(&mut self,i:u8,x:i32){let r=[SLIDER_SIZE,SLIDER_SMOOTH,SLIDER_LENGTH,SLIDER_WIDTH,SLIDER_RESPONSE][i as usize];let v=((x-r.0)as f32/r.2 as f32).clamp(0.,1.);match i{0=>self.draft.pointer_size=(12.+14.*v).round()as u32,1=>self.draft.smoothness=(1.+3.*v).round()as u32,2=>self.draft.trail_milliseconds=(70.+260.*v).round()as u32,3=>self.draft.trail_width=((1.2+3.8*v)*10.).round()/10.,_=>self.draft.orbit_response=(12.+53.*v).round()as u32}}
 fn select_card(&mut self,x:i32,y:i32)->bool{for i in 0..ROLES.len(){if R(357+(i%5)as i32*143,230+(i/5)as i32*65,135,58).hit(x,y){self.role=i;return true;}}false}
 unsafe fn click(&mut self,hwnd:HWND,x:i32,y:i32){unsafe{
   let r=|xx,yy,w,h|R(xx,yy,w,h).hit(x,y);
   if r(1015,8,39,34){ShowWindow(hwnd,SW_MINIMIZE);return;}if r(1060,8,39,34){ShowWindow(hwnd,SW_HIDE);return;}
   if let Some(i)=self.slider_at(x,y){self.slider=Some(i);SetCapture(hwnd);self.slide(i,x);return;}
   if r(40,200,268,163){if x>=300&&self.packs.len()>5{let max=self.packs.len()-5;self.scroll=((y-200)as usize*max/163).min(max);}else{self.select_pack(self.scroll+((y-200)/32)as usize);}return;}
   if r(40,378,170,38){self.import(hwnd,false,false);return;}if r(216,378,92,38){self.import(hwnd,true,false);return;}if r(40,423,268,35){let name=self.pack().name.clone();self.refresh_catalog(&name);self.status="КАТАЛОГ ОБНОВЛЁН".into();return;}
   for (i,t) in STYLES.iter().enumerate(){if r(40+(i%2)as i32*136,500+(i/2)as i32*39,130,34){self.draft.shape=t.to_string();self.draft.overrides.clear();return;}}
   for i in 0..6{if r(40+i as i32*45,615,39,34){self.color(COLORS[i]);return;}}
   if r(83,663,134,31){self.hex_edit=true;self.hex="#".into();return;}if r(230,663,78,31){self.accept_hex();return;}
   if self.select_card(x,y){return;}if r(357,497,229,36){self.cycle();return;}if r(593,497,237,36){self.import(hwnd,false,true);return;}
   if r(875,570,194,30){self.draft.trail_enabled=!self.draft.trail_enabled;return;}if r(875,609,194,30){self.draft.suspend_fullscreen=!self.draft.suspend_fullscreen;return;}if r(615,650,198,30){self.draft.click_pulse=!self.draft.click_pulse;return;}
   if r(24,755,300,53){if let Err(e)=self.reset(true){self.error(hwnd,e);}return;}if r(697,761,130,41){PostMessageW(hwnd,WM_APP+11,0,0);return;}if r(843,755,243,53){self.status="ПРИМЕНЕНИЕ…".into();InvalidateRect(hwnd,null(),0);UpdateWindow(hwnd);if let Err(e)=self.apply(){self.error(hwnd,e);}return;}
 }}
 unsafe fn error(&mut self,hwnd:HWND,e:Box<dyn std::error::Error+Send+Sync>){unsafe{self.status="ОШИБКА — ПРОВЕРЬ НАСТРОЙКИ".into();MessageBoxW(hwnd,wide(&e.to_string()).as_ptr(),wide("CursorFlux").as_ptr(),MB_OK|MB_ICONWARNING);}}
 unsafe fn import(&mut self,hwnd:HWND,folder:bool,merge:bool){unsafe{
    let chosen=if folder{pick_folder(hwnd)}else{pick_file(hwnd)};let Some(p)=chosen else{return;};let base=if merge{Some(self.pack().clone())}else{None};
    match model::import(&p,ROLES[self.role].key,base.as_ref()){Ok(pack)=>{let n=pack.name.clone();self.refresh_catalog(&n);self.select_pack(self.packs.iter().position(|p|p.name==n).unwrap_or(0));self.status=format!("ИМПОРТИРОВАНО: {}",pack.paths.len());},Err(e)=>self.error(hwnd,e)}
 }}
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
 if msg==WM_NCHITTEST{let (x,y)=point(lp);let mut pt=POINT{x,y};ScreenToClient(hwnd,&mut pt);if pt.y>=0&&pt.y<46&&pt.x<1008{return HTCAPTION as LRESULT;}return HTCLIENT as LRESULT;}
 if msg==WM_ERASEBKGND{return 1;}
 let handled=STATE.with(|state|{
  let Ok(mut cell)=state.try_borrow_mut()else{return None;};let Some(s)=cell.as_mut()else{return None;};
  match msg{
    WM_PAINT=>{s.render(hwnd);Some(0)},
    WM_TIMER=>{if !s.dragging&&IsWindowVisible(hwnd)!=0&&IsIconic(hwnd)==0{InvalidateRect(hwnd,&PREVIEW.rect(),0);}Some(0)},
    WM_ENTERSIZEMOVE=>{s.dragging=true;Some(0)},WM_EXITSIZEMOVE=>{s.dragging=false;InvalidateRect(hwnd,null(),0);Some(0)},
    WM_LBUTTONDOWN=>{let (x,y)=point(lp);s.click(hwnd,x,y);InvalidateRect(hwnd,null(),0);Some(0)},
    WM_LBUTTONDBLCLK=>{let (x,y)=point(lp);if s.select_card(x,y){s.cycle();InvalidateRect(hwnd,null(),0);}Some(0)},
    WM_LBUTTONUP=>{if s.slider.take().is_some(){ReleaseCapture();}Some(0)},
    WM_MOUSEMOVE=>{let (x,y)=point(lp);if let Some(i)=s.slider{s.slide(i,x);InvalidateRect(hwnd,null(),0);}else{let old=s.hover;s.hover=(x,y);if old.1<46||y<46{InvalidateRect(hwnd,&R(1014,4,90,42).rect(),0);}}Some(0)},
    WM_MOUSEWHEEL=>{let delta=((wp>>16)as u16)as i16;let max=s.packs.len().saturating_sub(5);s.scroll=if delta>0{s.scroll.saturating_sub(2)}else{(s.scroll+2).min(max)};InvalidateRect(hwnd,null(),0);Some(0)},
    WM_CHAR=>{if s.hex_edit{let c=char::from_u32(wp as u32).unwrap_or('\0');if c=='\u{8}'{if s.hex.len()>1{s.hex.pop();}}else if c=='\r'||c=='\n'{s.accept_hex();}else if c.is_ascii_hexdigit()&&s.hex.len()<7{s.hex.push(c.to_ascii_uppercase());}InvalidateRect(hwnd,null(),0);}Some(0)},
    WM_CLOSE=>{ShowWindow(hwnd,SW_HIDE);Some(0)},
    TRAY_MSG=>{let event=lp as u32;if event==WM_LBUTTONDBLCLK||event==WM_LBUTTONUP{ShowWindow(hwnd,SW_RESTORE);SetForegroundWindow(hwnd);}else if event==WM_RBUTTONUP{
       let menu=CreatePopupMenu();AppendMenuW(menu,MF_STRING,CMD_SHOW,wide("Открыть CursorFlux").as_ptr());AppendMenuW(menu,MF_STRING,CMD_RESET,wide("Вернуть системный курсор").as_ptr());AppendMenuW(menu,MF_SEPARATOR,0,null());AppendMenuW(menu,MF_STRING,CMD_EXIT,wide("Выйти").as_ptr());let mut p:POINT=zeroed();GetCursorPos(&mut p);SetForegroundWindow(hwnd);let choice=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_RIGHTBUTTON,p.x,p.y,0,hwnd,null());DestroyMenu(menu);if choice==CMD_SHOW as i32{ShowWindow(hwnd,SW_RESTORE);SetForegroundWindow(hwnd);}else if choice==CMD_RESET as i32{if let Err(e)=s.reset(true){s.error(hwnd,e);}InvalidateRect(hwnd,null(),0);}else if choice==CMD_EXIT as i32{PostMessageW(hwnd,WM_APP+11,0,0);}
    }Some(0)},
    WM_DESTROY=>{KillTimer(hwnd,TIMER_PREVIEW);Shell_NotifyIconW(NIM_DELETE,&s.tray);let _=s.reset(false);PostQuitMessage(0);Some(0)},
    _ if msg==WM_APP+11=>{KillTimer(hwnd,TIMER_PREVIEW);Shell_NotifyIconW(NIM_DELETE,&s.tray);let _=s.reset(false);DestroyWindow(hwnd);PostQuitMessage(0);Some(0)},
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
  STATE.with(|slot|{if let Some(mut s)=slot.borrow_mut().take(){let _=s.reset(false);}});CoUninitialize();Ok(())
 }
}
pub fn quit(){unsafe{let h=FindWindowW(wide("CursorFluxNativeStudio").as_ptr(),null());if !h.is_null(){PostMessageW(h,WM_APP+11,0,0);}}}
pub fn preview_file(path:&std::path::Path)->Res<()>{
 unsafe{let screen=GetDC(null_mut());let buffer=BackBuffer::new(screen);ReleaseDC(null_mut(),screen);let ui=Studio::new(Settings::default(),false);let c=Canvas{dc:buffer.dc};ui.draw_all(&c);
  let mut info:BITMAPINFO=zeroed();info.bmiHeader.biSize=size_of::<BITMAPINFOHEADER>()as u32;info.bmiHeader.biWidth=W;info.bmiHeader.biHeight=H;info.bmiHeader.biPlanes=1;info.bmiHeader.biBitCount=32;info.bmiHeader.biCompression=BI_RGB;
  let mut pix=vec![0u8;(W*H*4)as usize];let screen=GetDC(null_mut());SelectObject(buffer.dc,buffer.old);let rows=GetDIBits(screen,buffer.bmp,0,H as u32,pix.as_mut_ptr().cast(),&mut info,DIB_RGB_COLORS);SelectObject(buffer.dc,buffer.bmp);ReleaseDC(null_mut(),screen);if rows==0{return Err("Preview image read failed".into());}
  let mut bmp=Vec::with_capacity(54+pix.len());bmp.extend(b"BM");bmp.extend(((54+pix.len())as u32).to_le_bytes());bmp.extend([0u8;4]);bmp.extend(54u32.to_le_bytes());for x in [40u32,W as u32,H as u32]{bmp.extend(x.to_le_bytes());}bmp.extend(1u16.to_le_bytes());bmp.extend(32u16.to_le_bytes());for x in [0u32,(W*H*4)as u32,0,0,0,0]{bmp.extend(x.to_le_bytes());}bmp.extend(pix);std::fs::write(path,bmp)?;drop(ui);Ok(())
 }
}

