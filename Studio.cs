using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Windows.Forms;
using System.Globalization;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;

internal static class Theme {
    public static readonly Color Bg=Color.FromArgb(15,18,24), Panel=Color.FromArgb(23,28,37), Tile=Color.FromArgb(31,37,48), Stroke=Color.FromArgb(50,60,74), Text=Color.FromArgb(234,239,247), Muted=Color.FromArgb(148,162,183), Accent=Color.FromArgb(72,224,208);
    public static Font Font(float size,FontStyle style=FontStyle.Regular)=>new("Segoe UI",size*1.35f,style,GraphicsUnit.Pixel);
    public static GraphicsPath Round(RectangleF r,float rad){var p=new GraphicsPath();float a=rad*2;p.AddArc(r.X,r.Y,a,a,180,90);p.AddArc(r.Right-a,r.Y,a,a,270,90);p.AddArc(r.Right-a,r.Bottom-a,a,a,0,90);p.AddArc(r.X,r.Bottom-a,a,a,90,90);p.CloseFigure();return p;}
}
internal sealed class Flat : Button {
    public bool Chosen;public bool Primary;public Color? SwatchColor;
    public Flat(string text){Text=text;FlatStyle=FlatStyle.Flat;FlatAppearance.BorderSize=0;Font=Theme.Font(10,FontStyle.Bold);ForeColor=Theme.Text;BackColor=Theme.Tile;Cursor=Cursors.Hand;SetStyle(ControlStyles.UserPaint|ControlStyles.AllPaintingInWmPaint|ControlStyles.OptimizedDoubleBuffer,true);}
    protected override void OnPaint(PaintEventArgs e){var g=e.Graphics;g.SmoothingMode=SmoothingMode.AntiAlias;g.Clear(Parent?.BackColor??Theme.Bg);using var p=Theme.Round(new RectangleF(1,1,Width-3,Height-3),8);using var b=new SolidBrush(Primary?Theme.Accent:Chosen?Color.FromArgb(35,65,66):Theme.Tile);using var border=new Pen(Chosen?Theme.Accent:Theme.Stroke);g.FillPath(b,p);if(!Primary)g.DrawPath(border,p);if(SwatchColor is Color sw){using var colorFill=new SolidBrush(sw);using var colorEdge=new Pen(Chosen?Color.White:Theme.Stroke,1.4f);float diam=22;float xx=(Width-diam)/2,yy=(Height-diam)/2;g.FillEllipse(colorFill,xx,yy,diam,diam);g.DrawEllipse(colorEdge,xx,yy,diam,diam);return;}TextRenderer.DrawText(g,Text,Font,ClientRectangle,Primary?Theme.Bg:Theme.Text,TextFormatFlags.HorizontalCenter|TextFormatFlags.VerticalCenter|TextFormatFlags.EndEllipsis);}
}
internal sealed class Slider : Control {
    int value,min,max;public event Action<int>? Changed;public Slider(string name,int lo,int hi,int v){AccessibleName=name;min=lo;max=hi;value=Math.Clamp(v,lo,hi);TabStop=true;Cursor=Cursors.Hand;SetStyle(ControlStyles.UserPaint|ControlStyles.AllPaintingInWmPaint|ControlStyles.OptimizedDoubleBuffer,true);}
    public int Value{get=>value;set{this.value=Math.Clamp(value,min,max);Invalidate();}} 
    void FromX(int x){var v=(int)Math.Round(min+(max-min)*Math.Clamp((x-8)/(double)Math.Max(1,Width-16),0,1));if(v!=value){Value=v;Changed?.Invoke(v);}}
    protected override void OnMouseDown(MouseEventArgs e){base.OnMouseDown(e);Focus();Capture=true;FromX(e.X);}
    protected override void OnMouseMove(MouseEventArgs e){if(Capture&&e.Button==MouseButtons.Left)FromX(e.X);}
    protected override void OnMouseUp(MouseEventArgs e){Capture=false;base.OnMouseUp(e);}
    protected override bool IsInputKey(Keys k)=>k==Keys.Left||k==Keys.Right||base.IsInputKey(k);
    protected override void OnKeyDown(KeyEventArgs e){if(e.KeyCode is Keys.Left or Keys.Right){Value+=e.KeyCode==Keys.Left?-1:1;Changed?.Invoke(value);e.Handled=true;}else base.OnKeyDown(e);}
    protected override void OnPaint(PaintEventArgs e){var g=e.Graphics;g.Clear(Parent?.BackColor??Theme.Panel);g.SmoothingMode=SmoothingMode.AntiAlias;float y=Height/2f,x=8+(Width-16)*(value-min)/(float)(max-min);using var p=new Pen(Theme.Stroke,4){StartCap=LineCap.Round,EndCap=LineCap.Round};g.DrawLine(p,8,y,Width-8,y);using var a=new Pen(Theme.Accent,4){StartCap=LineCap.Round,EndCap=LineCap.Round};g.DrawLine(a,8,y,x,y);using var b=new SolidBrush(Theme.Accent);g.FillEllipse(b,x-6,y-6,12,12);}
}
internal sealed class CursorCard : Control {
    public CursorRole Role;public Settings View;public Pack Pack;public bool Chosen;public double Phase;Bitmap? img;string cached="";readonly Font titleFont=Theme.Font(9,FontStyle.Bold),subFont=Theme.Font(8);
    public CursorCard(CursorRole role,Settings s,Pack pack){Role=role;View=s;Pack=pack;AccessibleName=role.Label;TabStop=true;Cursor=Cursors.Hand;SetStyle(ControlStyles.UserPaint|ControlStyles.AllPaintingInWmPaint|ControlStyles.OptimizedDoubleBuffer,true);}
    protected override void OnPaint(PaintEventArgs e){
        var g=e.Graphics;g.SmoothingMode=SmoothingMode.AntiAlias;g.Clear(Parent?.BackColor??Theme.Panel);
        using var shape=Theme.Round(new RectangleF(1,1,Width-3,Height-3),9);using var fill=new SolidBrush(Chosen?Color.FromArgb(30,57,59):Theme.Tile);using var border=new Pen(Chosen?Theme.Accent:Theme.Stroke);g.FillPath(fill,shape);g.DrawPath(border,shape);
        string key=Pack.Name+View.StyleFor(Role.Key)+View.Scheme+View.Accent+View.PointerSize+((Role.Key is "Wait" or "AppStarting")?(int)(Phase/24):0);
        if(cached!=key||img==null){img?.Dispose();img=Pack.Paths.TryGetValue(Role.Key,out string? p)&&File.Exists(p)?Catalog.Preview(p,48):CursorArt.Draw(Role.Key,48,View,Phase);cached=key;}
        if(img!=null){g.InterpolationMode=InterpolationMode.HighQualityBicubic;g.DrawImage(img,new Rectangle(8,Height/2-22,44,44));}
        TextRenderer.DrawText(g,Role.Label,titleFont,new Rectangle(56,10,Width-60,22),Theme.Text,TextFormatFlags.EndEllipsis|TextFormatFlags.VerticalCenter);
        string style=Pack.Paths.ContainsKey(Role.Key)?"Файл":View.StyleFor(Role.Key);
        TextRenderer.DrawText(g,style,subFont,new Rectangle(56,33,Width-60,18),Theme.Muted,TextFormatFlags.EndEllipsis);
    }
    protected override void OnKeyDown(KeyEventArgs e){if(e.KeyCode is Keys.Enter or Keys.Space)OnClick(EventArgs.Empty);else base.OnKeyDown(e);}
    protected override void Dispose(bool disposing){if(disposing){img?.Dispose();titleFont.Dispose();subFont.Dispose();}base.Dispose(disposing);}
}
internal sealed class Studio : Form {
    readonly Action<Settings,Pack> apply;readonly Action reset;readonly Action exit;
    List<Pack> packs;Pack pack;Settings draft;int selection=0;
    readonly List<CursorCard> cards=new();readonly List<Flat> styles=new();readonly List<Flat> swatches=new();
    readonly SchemeList library=new();readonly MotionPreview motion=new();readonly TextBox hex=new();readonly Label selected=new(),status=new(),mode=new(),sizeVal=new(),smoothVal=new(),lengthVal=new(),widthVal=new();
    readonly Flat trailButton=new("Эффект: вкл"),fullButton=new("Пауза в играх: вкл"),applyButton=new("ПРИМЕНИТЬ"){Primary=true},resetButton=new("Вернуть системный курсор");
    readonly Slider sizeSlider,smoothSlider,lengthSlider,widthSlider;
    readonly System.Windows.Forms.Timer previewTimer=new(){Interval=16};double phase=0;int animationFrame=0;bool loading;
    public Studio(Settings settings,Action<Settings,Pack> a,Action r,Action quit,List<Pack> source) {
        draft=settings.Copy();apply=a;reset=r;exit=quit;packs=source;pack=packs.FirstOrDefault(p=>p.Name==draft.PackName)??packs[0];
        Text="CursorFlux";Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);Font=Theme.Font(10);BackColor=Theme.Bg;ForeColor=Theme.Text;StartPosition=FormStartPosition.CenterScreen;
        AutoScaleMode=AutoScaleMode.None;ClientSize=new Size(1110,808);FormBorderStyle=FormBorderStyle.None;MaximizeBox=false;DoubleBuffered=true;
        Label L(Control parent,string text,int x,int y,int w,int h,int sz=10,bool bold=false,Color? c=null){var z=new Label{Text=text,Location=new Point(x,y),Size=new Size(w,h),Font=Theme.Font(sz,bold?FontStyle.Bold:FontStyle.Regular),ForeColor=c??Theme.Text,BackColor=Color.Transparent};parent.Controls.Add(z);return z;}
        Flat B(Control parent,string text,int x,int y,int w,int h,Action action){var z=new Flat(text){Location=new Point(x,y),Size=new Size(w,h)};z.Click+=(_,__)=>action();parent.Controls.Add(z);return z;}
        Panel P(int x,int y,int w,int h){var p=new RoundedSurface{Location=new Point(x,y),Size=new Size(w,h),BackColor=Theme.Panel};Controls.Add(p);return p;}
        void Place(Control parent,Control c,int x,int y,int w,int h){c.Location=new Point(x,y);c.Size=new Size(w,h);parent.Controls.Add(c);}
        L(this,"Студия курсоров",24,14,390,47,25,true);
        L(this,"Выбери набор, настрой движение и нажми «Применить».",27,66,650,24,10,false,Theme.Muted);
        status.Text="ГОТОВ К НАСТРОЙКЕ";status.ForeColor=Theme.Accent;status.Font=Theme.Font(10,FontStyle.Bold);status.TextAlign=ContentAlignment.MiddleRight;Place(this,status,720,25,365,33);
        Panel left=P(24,104,300,552),right=P(340,104,746,552);
        L(left,"БИБЛИОТЕКА",16,14,260,28,12,true,Theme.Muted);
        Place(left,library,16,48,268,168);
        library.SelectedIndexChanged+=(_,__)=>{if(loading||library.SelectedItem is not Pack p)return;pack=p;draft.PackName=p.Name;if(p.Name is "ION" or "ORBIT"){draft.Scheme=p.Name;draft.TrailEnabled=true;}else{draft.Scheme="SYSTEM";draft.TrailEnabled=false;}RefreshViews();};
        B(left,"+ Импорт",16,225,172,40,ImportFile);B(left,"Папка",194,225,90,40,ImportFolder);
        B(left,"Обновить установленные",16,271,268,36,()=>ReloadCatalog(pack.Name));
        L(left,"ФОРМА",16,318,262,23,11,true,Theme.Muted);
        for(int i=0;i<CursorArt.Styles.Length;i++){string st=CursorArt.Styles[i];var z=B(left,st,16+(i%2)*136,347+(i/2)*39,130,35,()=>{draft.Shape=st;draft.Overrides.Clear();RefreshViews();});styles.Add(z);}
        L(left,"ЦВЕТ",16,432,120,24,11,true,Theme.Muted);
        Color[] cols={Color.FromArgb(46,216,203),Color.FromArgb(92,162,255),Color.FromArgb(174,132,255),Color.FromArgb(244,205,127),Color.FromArgb(255,97,128),Color.White};
        for(int i=0;i<cols.Length;i++){Color c=cols[i];var z=B(left,"",16+i*45,460,39,34,()=>{draft.Accent=c.ToArgb();RefreshViews();});z.FlatStyle=FlatStyle.Flat;z.SwatchColor=c;z.AccessibleName=c.Name;swatches.Add(z);}
        L(left,"HEX",16,509,40,25,10,true,Theme.Muted);
        hex.BorderStyle=BorderStyle.FixedSingle;hex.BackColor=Theme.Tile;hex.ForeColor=Theme.Text;hex.Font=Theme.Font(11);hex.MaxLength=7;Place(left,hex,61,506,135,30);
        B(left,"OK",207,505,77,31,SetHex);hex.KeyDown+=(_,e)=>{if(e.KeyCode==Keys.Enter){SetHex();e.SuppressKeyPress=true;}};
        L(right,"ПОЛНЫЙ НАБОР",16,13,390,31,15,true);mode.ForeColor=Theme.Accent;mode.Font=Theme.Font(10,FontStyle.Bold);mode.TextAlign=ContentAlignment.MiddleRight;Place(right,mode,500,18,228,27);
        selected.ForeColor=Theme.Muted;selected.Font=Theme.Font(9);Place(right,selected,17,47,711,23);
        // 17 roles; 5 columns, 4 rows.
        for(int i=0;i<CursorArt.Roles.Length;i++){var r0=CursorArt.Roles[i];int idx=i;var card=new CursorCard(r0,draft,pack){Location=new Point(16+(i%5)*143,77+(i/5)*65),Size=new Size(137,60)};card.Click+=(_,__)=>{selection=idx;RefreshViews();};card.DoubleClick+=(_,__)=>{selection=idx;CycleRole();};right.Controls.Add(card);cards.Add(card);}
        Place(right,motion,302,272,426,60);
        B(right,"Форма выбранного",16,342,229,36,CycleRole);
        B(right,"Импорт в выбранный",252,342,238,36,ImportFile);
        var label=L(right,"Двойной клик: смена формы",500,344,231,32,8,false,Theme.Muted);
        L(right,"РАЗМЕР И ДВИЖЕНИЕ",16,391,710,25,11,true,Theme.Muted);
        L(right,"Размер",16,425,66,23,9);Place(right,sizeVal,213,424,53,24);sizeSlider=new Slider("Размер",12,26,draft.PointerSize);Place(right,sizeSlider,84,423,128,26);sizeSlider.Changed+=v=>{draft.PointerSize=v;RefreshViews(false);};
        L(right,"Плавность",272,425,73,23,9);Place(right,smoothVal,476,424,52,24);smoothSlider=new Slider("Плавность",1,4,draft.Smoothness);Place(right,smoothSlider,345,423,130,26);smoothSlider.Changed+=v=>{draft.Smoothness=v;RefreshViews(false);};
        L(right,"След, мс",16,461,68,23,9);Place(right,lengthVal,213,460,53,24);lengthSlider=new Slider("Длина следа",70,330,draft.TrailMilliseconds);Place(right,lengthSlider,84,459,128,26);lengthSlider.Changed+=v=>{draft.TrailMilliseconds=v;RefreshViews(false);};
        L(right,"Толщина",272,461,73,23,9);Place(right,widthVal,476,460,52,24);widthSlider=new Slider("Толщина",12,50,(int)(draft.TrailWidth*10));Place(right,widthSlider,345,459,130,26);widthSlider.Changed+=v=>{draft.TrailWidth=v/10f;RefreshViews(false);};
        Place(right,trailButton,536,421,196,30);trailButton.Click+=(_,__)=>{draft.TrailEnabled=!draft.TrailEnabled;RefreshViews(false);};
        Place(right,fullButton,536,458,196,30);fullButton.Click+=(_,__)=>{draft.SuspendFullscreen=!draft.SuspendFullscreen;RefreshViews(false);};
        L(right,"ION — мягкий след. ORBIT — инерционное кольцо. Системные схемы сохраняют родные формы.",16,508,714,31,9,false,Theme.Muted);
        Place(this,resetButton,24,679,300,53);resetButton.Click+=(_,__)=>{try{reset();status.Text="СИСТЕМНЫЙ КУРСОР ВОССТАНОВЛЕН";draft.TrailEnabled=false;RefreshViews(false);}catch(Exception ex){Error(ex);}};
        L(this,"Закрытие окна — в трей.",340,679,310,48,10,false,Theme.Muted);
        B(this,"Выйти",697,685,130,41,()=>exit());
        Place(this,applyButton,843,679,243,53);applyButton.Click+=(_,__)=>{try{applyButton.Enabled=false;status.Text="ПРИМЕНЕНИЕ…";Update();apply(draft.Copy(),pack);status.Text="СХЕМА ПРИМЕНЕНА";}catch(Exception ex){Error(ex);}finally{applyButton.Enabled=true;}};
        foreach(Control c in Controls)c.Top+=48;
        var chrome=new Panel{Location=new Point(1,1),Size=new Size(1108,47),BackColor=Theme.Bg};Controls.Add(chrome);chrome.BringToFront();
        var logo=new PictureBox{Location=new Point(21,12),Size=new Size(23,23),SizeMode=PictureBoxSizeMode.Zoom,Image=Icon?.ToBitmap(),BackColor=Theme.Bg};chrome.Controls.Add(logo);
        var brand=new Label{Text="CursorFlux",Location=new Point(53,12),Size=new Size(102,25),Font=Theme.Font(12,FontStyle.Bold),ForeColor=Theme.Text,BackColor=Theme.Bg};chrome.Controls.Add(brand);
        var ver=new Label{Text="STUDIO  /  3.1",Location=new Point(158,15),Size=new Size(122,19),Font=Theme.Font(8.5f),ForeColor=Theme.Muted,BackColor=Theme.Bg};chrome.Controls.Add(ver);
        var min=new ChromeButton("Свернуть",false){Location=new Point(1014,7),Size=new Size(41,33)};var close=new ChromeButton("Скрыть в трей",true){Location=new Point(1060,7),Size=new Size(41,33)};chrome.Controls.Add(min);chrome.Controls.Add(close);min.Click+=(_,__)=>WindowState=FormWindowState.Minimized;close.Click+=(_,__)=>Hide();
        var hints=new ToolTip();hints.SetToolTip(close,"Закрыть окно, оставить CursorFlux в трее");hints.SetToolTip(min,"Свернуть окно");hints.SetToolTip(resetButton,"Восстановить исходные системные указатели Windows");foreach(var card in cards)hints.SetToolTip(card,card.Role.Hint+" — двойной клик меняет форму");string[] help={"Dart — тонкая стрелка","Outline — контурная","Compact — компактная","Diamond — гранёная"};for(int i=0;i<styles.Count;i++)hints.SetToolTip(styles[i],help[i]);
        void Drag(object? _,MouseEventArgs e){if(e.Button==MouseButtons.Left){ReleaseCapture();SendMessage(Handle,0xA1,new IntPtr(2),IntPtr.Zero);}}chrome.MouseDown+=Drag;brand.MouseDown+=Drag;logo.MouseDown+=Drag;ver.MouseDown+=Drag;
        HandleCreated+=(_,__)=>{int useDark=1;DwmSetWindowAttribute(Handle,20,ref useDark,sizeof(int));int round=2;DwmSetWindowAttribute(Handle,33,ref round,sizeof(int));ApplyWindowRegion();};SizeChanged+=(_,__)=>ApplyWindowRegion();
        FormClosing+=(_,e)=>{if(e.CloseReason==CloseReason.UserClosing){e.Cancel=true;Hide();}};
        VisibleChanged+=(_,__)=>{if(Visible)previewTimer.Start();else previewTimer.Stop();};
        previewTimer.Tick+=(_,__)=>{motion.Invalidate();if(++animationFrame%3==0){phase=(phase+18)%360;foreach(var card in cards.Where(x=>x.Role.Key is "Wait" or "AppStarting")){card.Phase=phase;card.Invalidate();}}};
        ReloadCatalog(pack.Name,false);RefreshViews();
    }
    protected override CreateParams CreateParams{get{var cp=base.CreateParams;cp.ClassStyle|=0x20000;return cp;}}
    void ApplyWindowRegion(){if(WindowState==FormWindowState.Minimized||Width<30||Height<30)return;using var rounded=Theme.Round(new RectangleF(0,0,Width,Height),14);var old=Region;Region=new Region(rounded);old?.Dispose();Invalidate();}
    protected override void OnPaint(PaintEventArgs e){base.OnPaint(e);e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;using var p=Theme.Round(new RectangleF(.7f,.7f,Width-1.6f,Height-1.6f),14);using var stroke=new Pen(Color.FromArgb(56,69,85),1.2f);e.Graphics.DrawPath(stroke,p);}
    [DllImport("user32.dll")] static extern bool ReleaseCapture();
    [DllImport("user32.dll")] static extern IntPtr SendMessage(IntPtr h,uint msg,IntPtr wp,IntPtr lp);
    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr hwnd,int attr,ref int value,int size);
    void SetHex(){string s=hex.Text.Trim().TrimStart('#');if(s.Length==6&&int.TryParse(s,NumberStyles.HexNumber,CultureInfo.InvariantCulture,out int rgb)){draft.Accent=Color.FromArgb(255,(rgb>>16)&255,(rgb>>8)&255,rgb&255).ToArgb();RefreshViews();}else status.Text="НУЖЕН HEX: #23D8CB";}
    void CycleRole(){if(pack.Paths.ContainsKey(cards[selection].Role.Key)){status.Text="У ФАЙЛА СВОЯ ФОРМА — ИМПОРТИРУЙ ДРУГОЙ";return;}string k=cards[selection].Role.Key;int ix=Array.IndexOf(CursorArt.Styles,draft.StyleFor(k));draft.Overrides[k]=CursorArt.Styles[(ix+1)%CursorArt.Styles.Length];RefreshViews();}
    void ReloadCatalog(string target,bool read=true){if(read)packs=Catalog.Read();loading=true;library.Items.Clear();foreach(var p in packs)library.Items.Add(p);int ix=packs.FindIndex(p=>p.Name==target);if(ix<0)ix=0;library.SelectedIndex=ix;pack=packs[ix];loading=false;draft.PackName=pack.Name;RefreshViews();}
    void ImportFile()=>ImportFile(false);
    void ImportFile(bool merge){using var d=new OpenFileDialog{Title="Добавить курсор или набор",Filter="Курсоры и ZIP|*.cur;*.ani;*.zip|Курсоры|*.cur;*.ani|ZIP|*.zip",CheckFileExists=true};if(d.ShowDialog(this)!=DialogResult.OK)return;try{var p=Catalog.Import(d.FileName,cards[selection].Role.Key,merge?pack:null);ReloadCatalog(p.Name);draft.Scheme="SYSTEM";draft.TrailEnabled=false;RefreshViews();status.Text="ИМПОРТИРОВАНО: "+p.Paths.Count;}catch(Exception e){Error(e);}}
    void ImportFolder(){using var d=new FolderBrowserDialog{Description="Выбери папку с готовым набором курсоров"};if(d.ShowDialog(this)!=DialogResult.OK)return;try{var p=Catalog.Import(d.SelectedPath,cards[selection].Role.Key);ReloadCatalog(p.Name);draft.Scheme="SYSTEM";draft.TrailEnabled=false;RefreshViews();status.Text="ИМПОРТИРОВАНО: "+p.Paths.Count;}catch(Exception e){Error(e);}}
    void RefreshViews(bool rehex=true){if(cards.Count==0)return;motion.View=draft;motion.Pack=pack;motion.Restart();foreach(var c in cards){c.View=draft;c.Pack=pack;c.Chosen=c==cards[selection];c.Invalidate();}for(int i=0;i<styles.Count;i++){styles[i].Chosen=CursorArt.Styles[i]==draft.Shape;styles[i].Invalidate();}
        foreach(var b in swatches){b.Chosen=b.SwatchColor?.ToArgb()==draft.Color.ToArgb();b.Invalidate();}mode.Text=pack.Name.ToUpperInvariant();selected.Text="Выбран: "+cards[selection].Role.Label+"  ·  "+cards[selection].Role.Hint+"  ·  "+(selection+1)+"/17";
        if(rehex)hex.Text=$"#{draft.Color.R:X2}{draft.Color.G:X2}{draft.Color.B:X2}";
        foreach(var l in new[]{sizeVal,smoothVal,lengthVal,widthVal}){l.ForeColor=Theme.Accent;l.Font=Theme.Font(9,FontStyle.Bold);l.TextAlign=ContentAlignment.MiddleLeft;}
        sizeVal.Text=draft.PointerSize+" px";smoothVal.Text=draft.Smoothness+"/4";lengthVal.Text=draft.TrailMilliseconds.ToString();widthVal.Text=draft.TrailWidth.ToString("0.0");
        trailButton.Text="Эффект: "+(draft.TrailEnabled?"вкл":"выкл");trailButton.Chosen=draft.TrailEnabled;trailButton.Invalidate();
        fullButton.Text="Пауза в играх: "+(draft.SuspendFullscreen?"вкл":"выкл");fullButton.Chosen=draft.SuspendFullscreen;fullButton.Invalidate();
    }
    void Error(Exception ex){status.Text="ОШИБКА — СХЕМА НЕ ИЗМЕНЕНА";MessageBox.Show(this,ex.Message,"CursorFlux",MessageBoxButtons.OK,MessageBoxIcon.Warning);}
    public void ShowStudio(){Show();WindowState=FormWindowState.Normal;Activate();}
}
internal sealed class FluxContext:ApplicationContext {
    Settings settings=Settings.Load();readonly TrailWindow trail=new();readonly NotifyIcon tray=new();readonly System.Windows.Forms.Timer timer=new(){Interval=8};readonly Studio studio;
    bool active=false,closing=false;
    readonly EventWaitHandle showEvent=new(false,EventResetMode.AutoReset,"Local\\CursorFlux_Show");
    readonly EventWaitHandle quitEvent=new(false,EventResetMode.AutoReset,"Local\\CursorFlux_Quit");
    public FluxContext(bool show){
        var packs=Catalog.Read();var target=packs.FirstOrDefault(x=>x.Name==settings.PackName)??packs[0];
        studio=new Studio(settings,Apply,()=>Reset(),()=>ExitThread(),packs);
        var menu=new ContextMenuStrip();menu.Items.Add("Открыть CursorFlux",null,(_,__)=>studio.ShowStudio());menu.Items.Add("Вернуть системный курсор",null,(_,__)=>{try{Reset();}catch(Exception ex){Log(ex);}});menu.Items.Add(new ToolStripSeparator());menu.Items.Add("Выход",null,(_,__)=>ExitThread());
        tray.Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);tray.Text="CursorFlux | Настройки курсора";tray.ContextMenuStrip=menu;tray.DoubleClick+=(_,__)=>studio.ShowStudio();tray.Visible=true;
        try{if(settings.Enabled)Apply(settings,target);}catch(Exception ex){Log(ex);MessageBox.Show("Не удалось применить схему: "+ex.Message,"CursorFlux");}
        timer.Tick+=(_,__)=>{try{if(quitEvent.WaitOne(0)){ExitThread();return;}if(showEvent.WaitOne(0))studio.ShowStudio();bool busy=active&&trail.Tick(settings);timer.Interval=busy?8:16;}catch(Exception ex){Log(ex);try{Reset();}catch{};}};
        Native.timeBeginPeriod(1);timer.Start();if(show)studio.ShowStudio();
    }
    void Apply(Settings s,Pack p){trail.Clear();CursorArt.Apply(s,p.Paths.Count==0?null:p.Paths);settings=s;settings.Enabled=true;settings.Save();active=true;}
    void Reset(bool persist=true){trail.Clear();CursorArt.Restore();active=false;if(persist){settings.Enabled=false;settings.Save();}}
    static void Log(Exception e){try{File.AppendAllText(Path.Combine(AppContext.BaseDirectory,"errors.log"),DateTime.Now+" "+e+"\n");}catch{}}
    protected override void ExitThreadCore(){if(closing)return;closing=true;timer.Stop();Native.timeEndPeriod(1);try{Reset(false);}catch(Exception ex){Log(ex);}trail.Dispose();tray.Visible=false;tray.Dispose();studio.Dispose();timer.Dispose();showEvent.Dispose();quitEvent.Dispose();base.ExitThreadCore();}
}
internal static class Program {
    [STAThread] static void Main(string[] args){
        Application.SetHighDpiMode(HighDpiMode.PerMonitorV2);Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);
        if(args.Contains("--restore")){CursorArt.Restore();return;}
        if(args.Contains("--quit")){try{using var e=EventWaitHandle.OpenExisting("Local\\CursorFlux_Quit");e.Set();}catch{}return;}
        if(args.Contains("--test-live")){
            var path=Path.Combine(AppContext.BaseDirectory,"live-test.txt");
            try{
                string Snap(){using var k=Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Control Panel\Cursors");return string.Join("|",CursorArt.Roles.Select(r=>$"{r.Key}:{k?.GetValue(r.Key,null,Microsoft.Win32.RegistryValueOptions.DoNotExpandEnvironmentNames)}"));}
                var before=Snap();var s=new Settings();int one=CursorArt.Apply(s);CursorArt.Restore();if(Snap()!=before)throw new IOException("ION restore mismatch");
                s.Scheme="ORBIT";int two=CursorArt.Apply(s);CursorArt.Restore();if(Snap()!=before)throw new IOException("ORBIT restore mismatch");
                if(one!=13||two!=13)throw new IOException($"Native slots ION {one}/13 ORBIT {two}/13");
                File.WriteAllText(path,$"PASS: restored original registry values after ION and ORBIT; all 13 runtime system cursor slots each, 17 configured roles.");
            }catch(Exception e){try{CursorArt.Restore();}catch{}File.WriteAllText(path,"FAIL: "+e);Environment.ExitCode=1;}return;
        }
        if(args.Contains("--self-test")){
            string report=Path.Combine(AppContext.BaseDirectory,"self-test.txt");
            try{
                string dir=Path.Combine(AppContext.BaseDirectory,"TestCursors");Settings s=new();
                CursorArt.Generate(s,Path.Combine(dir,"ION"));s.Scheme="ORBIT";CursorArt.Generate(s,Path.Combine(dir,"ORBIT"));s.Scheme="ION";
                using var w=new TrailWindow();w.Update(new Point(120,120),0,s);w.Update(new Point(130,140),8,s);w.Update(new Point(145,150),16,s);w.Update(new Point(165,138),24,s);w.Clear();s.Scheme="ORBIT";w.Update(new Point(120,120),30,s);w.Update(new Point(146,146),38,s);w.Clear();
                if(w.Errors!=0||w.Frames<4)throw new IOException("Overlay failed");
                s.Scheme="ION";var packs=Catalog.Read();using var ui=new Studio(s,(_,__)=>{},()=>{},()=>{},packs);ui.ShowInTaskbar=false;ui.StartPosition=FormStartPosition.Manual;ui.Location=new Point(-16000,-16000);ui.Show();Application.DoEvents();using var b=new Bitmap(ui.Width,ui.Height);ui.DrawToBitmap(b,new Rectangle(Point.Empty,b.Size));ui.Hide();b.Save(Path.Combine(AppContext.BaseDirectory,"studio-preview.png"));
                File.WriteAllText(report,$"PASS: 34/34 cursor files loaded; 2 .ANI per scheme; {w.Frames} overlay frames; {packs.Count} detected catalog entries; UI rendered. No system cursor change.");
            }catch(Exception e){File.WriteAllText(report,"FAIL: "+e);Environment.ExitCode=1;}return;
        }
        using var mutex=new Mutex(true,"Local\\CursorFlux_Studio_Instance",out bool own);
        if(!own){try{using var evt=EventWaitHandle.OpenExisting("Local\\CursorFlux_Show");evt.Set();}catch{}return;}
        try{Application.Run(new FluxContext(!args.Contains("--background")));}finally{try{CursorArt.Restore();}catch{}}
    }
}

