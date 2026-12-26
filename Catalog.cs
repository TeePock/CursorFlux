using Microsoft.Win32;
using System.IO.Compression;
using System.Text.Json;
using System.Runtime.InteropServices;
using System.Drawing;
using System.Drawing.Imaging;

internal sealed record Pack(string Name,string Kind,Dictionary<string,string> Paths){
    public override string ToString()=>Name+"  •  "+Kind;
}
internal static class Catalog {
    static readonly string[] Order={"Arrow","Help","AppStarting","Wait","Crosshair","IBeam","NWPen","No","SizeNS","SizeWE","SizeNWSE","SizeNESW","SizeAll","UpArrow","Hand","Pin","Person"};
    static string Base=>Path.Combine(AppContext.BaseDirectory,"Packs");
    static string Index=>Path.Combine(Base,"index.json");
    static string WindowsDir=>Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),"Cursors");
    static Dictionary<string,string> Stock(string suffix=""){
        var names=new Dictionary<string,string>{{"Arrow","aero_arrow"},{"Help","aero_helpsel"},{"AppStarting","aero_working"},{"Wait","aero_busy"},{"Crosshair","cross_r"},{"IBeam","beam_r"},{"NWPen","aero_pen"},{"No","aero_unavail"},{"SizeNS","aero_ns"},{"SizeWE","aero_ew"},{"SizeNWSE","aero_nwse"},{"SizeNESW","aero_nesw"},{"SizeAll","aero_move"},{"UpArrow","aero_up"},{"Hand","aero_link"},{"Pin","aero_pin"},{"Person","aero_person"}};
        return names.ToDictionary(x=>x.Key,x=>Path.Combine(WindowsDir,x.Value+(x.Value.StartsWith("aero_")?suffix:"")+(x.Key is "AppStarting" or "Wait"?".ani":".cur")));
    }
    static string Clean(string file)=>Environment.ExpandEnvironmentVariables(file.Trim().Trim('"'));
    public static List<Pack> Read(){
        var packs=new List<Pack>{new("ION","НОВЫЙ",new()),new("ORBIT","НОВЫЙ",new())};
        foreach(var p in new[]{("", "Windows — стандарт"),("_l","Windows — крупный"),("_xl","Windows — очень крупный")})packs.Add(new(p.Item2,"СИСТЕМНЫЙ",Stock(p.Item1)));
        void Scan(RegistryKey parent,string path){
            using var k=parent.OpenSubKey(path);if(k==null)return;
            foreach(string name in k.GetValueNames()){
                if(k.GetValue(name) is not string v||string.IsNullOrWhiteSpace(v))continue;
                var args=v.Split(',');var map=Stock();for(int i=0;i<Math.Min(args.Length,Order.Length);i++){var f=Clean(args[i]);if(File.Exists(f)&&IsCursor(f))map[Order[i]]=f;}
                if(!packs.Any(p=>p.Name==name))packs.Add(new(name,"УСТАНОВЛЕН",map));
            }
        }
        try{Scan(Registry.CurrentUser,@"Control Panel\Cursors\Schemes");Scan(Registry.LocalMachine,@"SOFTWARE\Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes");Scan(Registry.LocalMachine,@"Control Panel\Cursors\Schemes");}catch{}
        try{using var k=Registry.CurrentUser.OpenSubKey(@"Control Panel\Cursors");if(k!=null){var map=Stock();foreach(var r in Order){var v=Clean(k.GetValue(r) as string??"");if(File.Exists(v)&&IsCursor(v)&&!v.StartsWith(Path.Combine(AppContext.BaseDirectory,"Cursors"),StringComparison.OrdinalIgnoreCase))map[r]=v;}packs.Add(new("Текущая схема Windows","ОБНАРУЖЕНА",map));}}catch{}
        packs.AddRange(Imported());return packs;
    }
    static List<Pack> Imported(){try{return JsonSerializer.Deserialize<List<Pack>>(File.ReadAllText(Index))??new();}catch{return new();}}
    static bool IsCursor(string f)=>Path.GetExtension(f).Equals(".cur",StringComparison.OrdinalIgnoreCase)||Path.GetExtension(f).Equals(".ani",StringComparison.OrdinalIgnoreCase);
    static string Canonical(string f){string n=Path.GetFileNameWithoutExtension(f).ToLowerInvariant();n=System.Text.RegularExpressions.Regex.Replace(n,"[^a-z0-9]","");
        var rules=new (string,string[])[]{("AppStarting",new[]{"appstarting","working","background"}),("SizeNWSE",new[]{"nwse","diagonal1","size1"}),("SizeNESW",new[]{"nesw","diagonal2","size2"}),("SizeWE",new[]{"sizewe","horizontal","ew","size3"}),("SizeNS",new[]{"sizens","vertical","ns","size4"}),("SizeAll",new[]{"sizeall","move","allmove"}),("Crosshair",new[]{"crosshair","cross","precision"}),("IBeam",new[]{"ibeam","beam","text"}),("Hand",new[]{"hand","link","pointing"}),("Wait",new[]{"busy","wait","loading"}),("No",new[]{"unavail","nodrop","forbidden","no"}),("Help",new[]{"help","question"}),("NWPen",new[]{"pen","handwriting"}),("UpArrow",new[]{"uparrow","alternate","up"}),("Pin",new[]{"pin","location"}),("Person",new[]{"person","contact"}),("Arrow",new[]{"arrow","normal","pointer","default"})};
        foreach(var rule in rules)if(rule.Item2.Any(x=>n==x||n.EndsWith(x)||n.StartsWith(x)))return rule.Item1;
        return "";
    }
    static void Check(string path){if(!IsCursor(path)||new FileInfo(path).Length>12*1024*1024)throw new IOException("Ожидается .cur/.ani размером до 12 МБ.");var h=CursorArt.LoadCursorFromFile(path);if(h==IntPtr.Zero)throw new IOException("Windows не смогла прочитать курсор "+Path.GetFileName(path));Native.DestroyCursor(h);}
    public static Pack Import(string input,string selectedRole,Pack? merge=null){
        Directory.CreateDirectory(Base);string name=Path.GetFileNameWithoutExtension(Path.TrimEndingDirectorySeparator(input));string dir=Path.Combine(Base,Guid.NewGuid().ToString("N"));Directory.CreateDirectory(dir);
        var map=merge!=null?new Dictionary<string,string>(merge.Paths):new Dictionary<string,string>();int i=0;
        void Add(string f,string role){Check(f);if(role=="")return;string dest=Path.Combine(dir,role+Path.GetExtension(f).ToLowerInvariant());File.Copy(f,dest,true);map[role]=dest;}
        if(Directory.Exists(input)){foreach(var f in Directory.EnumerateFiles(input,"*",SearchOption.TopDirectoryOnly).Where(IsCursor).Take(100)){var role=Canonical(f);if(role!=""&&!map.ContainsKey(role))Add(f,role);}}
        else if(Path.GetExtension(input).Equals(".zip",StringComparison.OrdinalIgnoreCase)){
            using var z=ZipFile.OpenRead(input);long total=0;
            foreach(var e in z.Entries.Where(x=>IsCursor(x.Name)).Take(100)){if(e.Length>12*1024*1024||total+e.Length>80*1024*1024)throw new IOException("Слишком большой архив курсоров.");total+=e.Length;var role=Canonical(e.Name);if(role==""||map.ContainsKey(role))continue;string f=Path.Combine(dir,"tmp"+(++i)+Path.GetExtension(e.Name));e.ExtractToFile(f);Add(f,role);File.Delete(f);}
        }else Add(input,selectedRole);
        if(map.Count==0)throw new IOException("Не удалось распознать роли файлов. Выбери отдельный файл и нужное состояние.");
        var packs=Imported();string unique=merge!=null?(merge.Kind=="ИМПОРТ"?merge.Name:merge.Name+" — Custom"):name;int n=2;if(merge?.Kind=="ИМПОРТ")packs.RemoveAll(p=>p.Name==merge.Name);while(packs.Any(p=>p.Name==unique))unique=name+" "+n++;var pack=new Pack(unique,"ИМПОРТ",map);packs.Add(pack);File.WriteAllText(Index,JsonSerializer.Serialize(packs,new JsonSerializerOptions{WriteIndented=true}));return pack;
    }
    public static Bitmap Preview(string path,int n){
        var b=new Bitmap(n,n,PixelFormat.Format32bppArgb);var h=CursorArt.LoadCursorFromFile(path);if(h==IntPtr.Zero)return b;
        try{using var g=Graphics.FromImage(b);g.Clear(Color.Transparent);var dc=g.GetHdc();try{DrawIconEx(dc,0,0,h,n,n,0,IntPtr.Zero,3);}finally{g.ReleaseHdc(dc);}}finally{Native.DestroyCursor(h);}return b;
    }
    [DllImport("user32.dll")] static extern bool DrawIconEx(IntPtr dc,int x,int y,IntPtr icon,int cx,int cy,int step,IntPtr brush,int flags);
}

