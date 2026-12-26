using Microsoft.Win32;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;

internal sealed class Settings {
    public int Accent {get;set;}=Color.FromArgb(46,216,203).ToArgb();
    public int TrailMilliseconds {get;set;}=170;
    public float TrailWidth {get;set;}=2.4f;
    public int PointerSize {get;set;}=17;
    public int Smoothness {get;set;}=3;
    public string Scheme {get;set;}="ION";
    public string Shape {get;set;}="Dart";
    public string PackName {get;set;}="ION";
    public bool TrailEnabled {get;set;}=true;
    public bool Enabled {get;set;}=true;
    public bool SuspendFullscreen {get;set;}=true;
    public Dictionary<string,string> Overrides {get;set;}=new();
    [System.Text.Json.Serialization.JsonIgnore] public Color Color=>Color.FromArgb(Accent);
    static string PathName=>Path.Combine(AppContext.BaseDirectory,"settings.json");
    public string StyleFor(string role)=>Overrides.TryGetValue(role,out var v)?v:Shape;
    public static Settings Load(){try{
        string old=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"IONCursor","App","settings.json");
        var p=File.Exists(PathName)?PathName:old;
        var s=JsonSerializer.Deserialize<Settings>(File.ReadAllText(p));
        if(s!=null){s.PointerSize=Math.Clamp(s.PointerSize,12,26);s.TrailMilliseconds=Math.Clamp(s.TrailMilliseconds,70,330);s.TrailWidth=Math.Clamp(s.TrailWidth,1.2f,5f);s.Smoothness=Math.Clamp(s.Smoothness,1,4);s.Overrides??=new();return s;}
    }catch{}return new();}
    public void Save(){string p=PathName+".tmp";File.WriteAllText(p,JsonSerializer.Serialize(this,new JsonSerializerOptions{WriteIndented=true}));File.Move(p,PathName,true);}
    public Settings Copy()=>JsonSerializer.Deserialize<Settings>(JsonSerializer.Serialize(this))!;
}
internal record CursorRole(string Key,string Label,string Hint,uint Id);
internal static class CursorArt {
    internal static readonly CursorRole[] Roles={
        new("Arrow","Указатель","Стандартный выбор",32512),new("Hand","Ссылка","Интерактивная ссылка",32649),
        new("IBeam","Текст","Редактирование текста",32513),new("Wait","Загрузка","Ожидание",32514),
        new("AppStarting","Фон","Приложение запускается",32650),new("Crosshair","Точность","Перекрестие",32515),
        new("SizeWE","Ширина","Горизонтальный размер",32644),new("SizeNS","Высота","Вертикальный размер",32645),
        new("SizeNWSE","Диаг. ↘","Диагональное изменение",32642),new("SizeNESW","Диаг. ↗","Диагональное изменение",32643),
        new("SizeAll","Сдвиг","Четыре направления",32646),new("No","Запрет","Недоступное действие",32648),
        new("UpArrow","Альтерн.","Альтернативный выбор",32516),new("Help","Справка","Помощь",32651),
        new("NWPen","Перо","Рукописный ввод",32631),new("Pin","Метка","Выбор места",32671),new("Person","Контакт","Выбор человека",32672)
    };
    public static readonly string[] Styles={"Dart","Outline","Compact","Diamond"};
    static bool IsTip(string k)=>k is "Arrow" or "Hand" or "AppStarting" or "Help" or "NWPen" or "UpArrow";
    public static Point Hotspot(string key,int size,Settings s){
        int unit=(int)Math.Round(size/32f*2);
        if(key=="Arrow"&&s.Scheme=="ORBIT")return new(size/2,size/2);
        if(key=="UpArrow")return new(size/2,unit);
        if(key=="Hand")return new((int)Math.Round(size/32f*5),unit);
        return IsTip(key)?new(unit,unit):new(size/2,size/2);
    }
    public static Bitmap Draw(string key,int size,Settings s,double phase=0){
        Bitmap b=new(size,size,PixelFormat.Format32bppArgb);using Graphics g=Graphics.FromImage(b);
        g.SmoothingMode=SmoothingMode.AntiAlias;g.PixelOffsetMode=PixelOffsetMode.HighQuality;g.Clear(Color.Transparent);
        float k=size/32f;g.ScaleTransform(k,k);
        Color c=Color.FromArgb(255,s.Color); Color edge=Color.FromArgb(245,13,22,28);
        string style=s.StyleFor(key);float sc=s.PointerSize/20f; float weight=style=="Compact"?1.5f:style=="Outline"?1.6f:1.75f;
        void Line(params PointF[] points){using var back=new Pen(edge,weight+1.6f){StartCap=LineCap.Round,EndCap=LineCap.Round,LineJoin=LineJoin.Round};using var ink=new Pen(c,weight){StartCap=LineCap.Round,EndCap=LineCap.Round,LineJoin=LineJoin.Round};g.DrawLines(back,points);g.DrawLines(ink,points);}
        void Shape(PointF[] points,bool filled=true){using var ink=new Pen(c,weight){LineJoin=LineJoin.Round};using var back=new Pen(edge,weight+1.3f){LineJoin=LineJoin.Round};g.DrawPolygon(back,points);if(filled){using var f=new SolidBrush(c);g.FillPolygon(f,points);}else g.DrawPolygon(ink,points);}
        void Circle(float x,float y,float r,bool filled=false){using var back=new Pen(edge,weight+1.4f);using var ink=new Pen(c,weight);g.DrawEllipse(back,x-r,y-r,r*2,r*2);if(filled){using var f=new SolidBrush(c);g.FillEllipse(f,x-r,y-r,r*2,r*2);}else g.DrawEllipse(ink,x-r,y-r,r*2,r*2);}
        void Arc(float x,float y,float r,double p){using var back=new Pen(edge,weight+1.4f){StartCap=LineCap.Round,EndCap=LineCap.Round};using var ink=new Pen(c,weight){StartCap=LineCap.Round,EndCap=LineCap.Round};g.DrawArc(back,x-r,y-r,r*2,r*2,(float)p,240);g.DrawArc(ink,x-r,y-r,r*2,r*2,(float)p,240);}
        // Local glyph coordinates relative to the hotspot; scale keeps the glyph compact.
        Point hot=Hotspot(key,size,s);g.TranslateTransform(hot.X/k,hot.Y/k);g.ScaleTransform(sc,sc);
        if(key=="Arrow"&&s.Scheme=="ORBIT"){Circle(0,0,style=="Compact"?2.0f:2.6f,true);return b;}
        void Arrow(float z=1){
            PointF[] a=style switch{
                "Outline"=>new PointF[]{new(0,0),new(2*z,18*z),new(7*z,11*z),new(15*z,10*z)},
                "Compact"=>new PointF[]{new(0,0),new(1.7f*z,15*z),new(6*z,9.5f*z),new(12*z,8.5f*z)},
                "Diamond"=>new PointF[]{new(0,0),new(2*z,16*z),new(6.7f*z,10*z),new(14*z,8*z),new(7.5f*z,5.5f*z)},
                _=>new PointF[]{new(0,0),new(1.8f*z,17*z),new(6.8f*z,10*z),new(14*z,9*z)}};
            Shape(a,style!="Outline");
        }
        void DoubleArrow(float angle){var gs=g.Save();g.RotateTransform(angle);Line(new(-8,0),new(8,0));Line(new(-4,-4),new(-8,0),new(-4,4));Line(new(4,-4),new(8,0),new(4,4));g.Restore(gs);}
        switch(key){
            case "Arrow":Arrow();break;
            case "Hand":
              // raised forefinger; rounded contoured hand remains recognizable and hotspot correct.
              Shape(new PointF[]{new(0,0),new(2,-.25f),new(3,1),new(3,7),new(5,5),new(7,6),new(8,7),new(10,6.8f),new(12,9),new(12,13),new(9,18),new(3,18),new(-.5f,14),new(-3.2f,9.5f),new(-1.5f,8),new(0,10)},style!="Outline");break;
            case "IBeam":Line(new(-4,-8),new(4,-8));Line(new(0,-8),new(0,8));Line(new(-4,8),new(4,8));break;
            case "Wait":Arc(0,0,6.5f,phase);break;
            case "AppStarting":Arrow(.78f);Arc(13,14,4.2f,phase);break;
            case "Crosshair":Line(new(-8,0),new(-2,0));Line(new(2,0),new(8,0));Line(new(0,-8),new(0,-2));Line(new(0,2),new(0,8));Circle(0,0,.7f,true);break;
            case "SizeWE":DoubleArrow(0);break; case "SizeNS":DoubleArrow(90);break;case "SizeNWSE":DoubleArrow(45);break;case "SizeNESW":DoubleArrow(-45);break;
            case "SizeAll":DoubleArrow(0);DoubleArrow(90);break;
            case "No":Circle(0,0,7);Line(new(-4.8f,-4.8f),new(4.8f,4.8f));break;
            case "UpArrow":Shape(new PointF[]{new(0,0),new(-5,7),new(-2,7),new(-2,15),new(2,15),new(2,7),new(5,7)},style!="Outline");break;
            case "Help":Arrow(.72f);Arc(15,9,3.8f,190);Line(new(15,12),new(15,14));Circle(15,17,1,true);break;
            case "NWPen":Shape(new PointF[]{new(0,0),new(4,1),new(14,11),new(11,14),new(1,4)},style!="Outline");Line(new(9,8),new(12,11));break;
            case "Pin":Circle(0,-3,4.9f);Line(new(-3.7f,.5f),new(0,8),new(3.7f,.5f));Circle(0,-3,1.5f,true);break;
            case "Person":Circle(0,-5,3.4f);Arc(0,7,5.5f,185);Line(new(-5,7),new(-5,9),new(5,9),new(5,7));break;
        }
        return b;
    }
    static byte[] Dib(Bitmap b){
        int n=b.Width,maskStride=((n+31)/32)*4;
        using var ms=new MemoryStream();using var w=new BinaryWriter(ms);
        w.Write(40);w.Write(n);w.Write(n*2);w.Write((ushort)1);w.Write((ushort)32);w.Write(0);w.Write(n*n*4+maskStride*n);w.Write(0);w.Write(0);w.Write(0);w.Write(0);
        for(int y=n-1;y>=0;y--)for(int x=0;x<n;x++){Color c=b.GetPixel(x,y);w.Write(c.B);w.Write(c.G);w.Write(c.R);w.Write(c.A);}
        for(int y=n-1;y>=0;y--){var mask=new byte[maskStride];for(int x=0;x<n;x++)if(b.GetPixel(x,y).A==0)mask[x/8]|=(byte)(128>>(x%8));w.Write(mask);}
        return ms.ToArray();
    }
    public static byte[] Cur(string role,Settings s,double phase=0){
        int[] sizes={32,48,64};var frames=new List<byte[]>();foreach(int n in sizes){using var b=Draw(role,n,s,phase);frames.Add(Dib(b));}
        using var ms=new MemoryStream();using var w=new BinaryWriter(ms);w.Write((ushort)0);w.Write((ushort)2);w.Write((ushort)sizes.Length);
        int offset=6+16*sizes.Length;
        for(int i=0;i<sizes.Length;i++){int n=sizes[i];Point pt=Hotspot(role,n,s);w.Write((byte)n);w.Write((byte)n);w.Write((byte)0);w.Write((byte)0);w.Write((ushort)pt.X);w.Write((ushort)pt.Y);w.Write(frames[i].Length);w.Write(offset);offset+=frames[i].Length;}
        foreach(var f in frames)w.Write(f);return ms.ToArray();
    }
    static void Four(BinaryWriter w,string s)=>w.Write(Encoding.ASCII.GetBytes(s));
    static void Chunk(BinaryWriter w,string name,byte[] content){Four(w,name);w.Write(content.Length);w.Write(content);if((content.Length&1)!=0)w.Write((byte)0);}
    public static byte[] Ani(string role,Settings s){
        const int count=30;
        using var payload=new MemoryStream();using var p=new BinaryWriter(payload);Four(p,"ACON");
        using var hdr=new MemoryStream();using(var h=new BinaryWriter(hdr,Encoding.ASCII,true)){h.Write(36);h.Write(count);h.Write(count);h.Write(0);h.Write(0);h.Write(0);h.Write(0);h.Write(2);h.Write(1);}
        Chunk(p,"anih",hdr.ToArray());
        using var list=new MemoryStream();using(var l=new BinaryWriter(list,Encoding.ASCII,true)){Four(l,"fram");for(int f=0;f<count;f++)Chunk(l,"icon",Cur(role,s,360.0*f/count));}
        Chunk(p,"LIST",list.ToArray());
        using var result=new MemoryStream();using var w=new BinaryWriter(result);Chunk(w,"RIFF",payload.ToArray());return result.ToArray();
    }
    [DllImport("user32.dll",CharSet=CharSet.Unicode,SetLastError=true)] internal static extern IntPtr LoadCursorFromFile(string file);
    [DllImport("user32.dll",CharSet=CharSet.Unicode,SetLastError=true)] internal static extern IntPtr LoadCursor(IntPtr h,IntPtr id);
    public static string Generate(Settings s,string directory,Dictionary<string,string>? selected=null){
        Directory.CreateDirectory(directory);
        foreach(var r in Roles){
            bool anim=r.Key is "Wait" or "AppStarting";string path=Path.Combine(directory,r.Key+(anim?".ani":".cur"));
            if(selected!=null&&selected.TryGetValue(r.Key,out var external)&&File.Exists(external)){path=Path.Combine(directory,r.Key+Path.GetExtension(external).ToLowerInvariant());File.Copy(external,path,true);}else File.WriteAllBytes(path,anim?Ani(r.Key,s):Cur(r.Key,s));
            var h=LoadCursorFromFile(path);if(h==IntPtr.Zero)throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error(),"Windows rejected "+r.Key);
            Native.DestroyCursor(h);
        }
        return directory;
    }
    record SavedValue(string Key,bool Exists,string? Value,RegistryValueKind Kind);
    static string Backup=>Path.Combine(AppContext.BaseDirectory,"cursor-backup.json");
    static string Root()=>Path.Combine(AppContext.BaseDirectory,"Cursors");
    // Save exactly the user's current 17 cursor values once. Registry paths are restored on exit.
    public static int Apply(Settings s,Dictionary<string,string>? selected=null){
        string dir=Generate(s,Path.Combine(Root(),DateTime.UtcNow.ToString("yyyyMMddHHmmssfff")+"_"+Guid.NewGuid().ToString("N")[..6]),selected);
        using var key=Registry.CurrentUser.OpenSubKey(@"Control Panel\Cursors",true)??throw new InvalidOperationException("Cursor settings unavailable.");
        if(!File.Exists(Backup)){
            var values=Roles.Select(r=>{bool exists=key.GetValueNames().Contains(r.Key,StringComparer.OrdinalIgnoreCase);var v=key.GetValue(r.Key,null,RegistryValueOptions.DoNotExpandEnvironmentNames);if(exists&&v is not string)throw new InvalidOperationException("Unexpected cursor registry value: "+r.Key);return new SavedValue(r.Key,exists,v as string,exists?key.GetValueKind(r.Key):RegistryValueKind.String);}).ToArray();
            string tmp=Backup+".tmp";File.WriteAllText(tmp,JsonSerializer.Serialize(values));File.Move(tmp,Backup);
        }
        try{
            foreach(var r in Roles)key.SetValue(r.Key,Directory.GetFiles(dir,r.Key+".*").Single(),RegistryValueKind.String);
            if(!Native.SystemParametersInfo(0x0057,0,IntPtr.Zero,0))throw new System.ComponentModel.Win32Exception();
            // The documented runtime replacements ensure 13 standard roles update immediately.
            int applied=0;
            foreach(var r in Roles.Where(r=>r.Id is 32512 or 32513 or 32514 or 32515 or 32516 or 32642 or 32643 or 32644 or 32645 or 32646 or 32648 or 32649 or 32650)){
                var h=LoadCursorFromFile(Directory.GetFiles(dir,r.Key+".*").Single());if(h!=IntPtr.Zero){if(Native.SetSystemCursor(h,r.Id))applied++;else Native.DestroyCursor(h);}
            }
            File.WriteAllText(Path.Combine(AppContext.BaseDirectory,"active-scheme.txt"),$"{s.Scheme}; {s.Shape}; 17 files; {applied}/13 runtime cursor slots; {dir}");
            // Prune old generations created by this application only, after the new scheme has loaded.
            foreach(var old in Directory.EnumerateDirectories(Root()))if(old!=dir&&(File.GetAttributes(old)&FileAttributes.ReparsePoint)==0&&System.Text.RegularExpressions.Regex.IsMatch(Path.GetFileName(old),@"^\d{17}_[0-9a-f]{6}$")){try{Directory.Delete(old,true);}catch{}}
            return applied;
        }catch{Restore();throw;}
    }
    public static void Restore(){
        if(File.Exists(Backup)){
            var values=JsonSerializer.Deserialize<SavedValue[]>(File.ReadAllText(Backup))??throw new InvalidOperationException("Cursor backup damaged.");
            using var key=Registry.CurrentUser.OpenSubKey(@"Control Panel\Cursors",true)??throw new InvalidOperationException();
            foreach(var v in values){
                // Don't overwrite changes independently made in Windows while CursorFlux was active.
                var current=key.GetValue(v.Key) as string;
                if(current==null||!current.StartsWith(Root()+Path.DirectorySeparatorChar,StringComparison.OrdinalIgnoreCase))continue;
                if(v.Exists)key.SetValue(v.Key,v.Value??"",v.Kind);else key.DeleteValue(v.Key,false);
            }
            if(!Native.SystemParametersInfo(0x0057,0,IntPtr.Zero,0))throw new System.ComponentModel.Win32Exception();
            File.Delete(Backup);
        }else Native.SystemParametersInfo(0x0057,0,IntPtr.Zero,0);
    }
}

