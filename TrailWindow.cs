using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Diagnostics;
using System.Windows.Forms;
using System.Collections.Generic;
internal sealed class TrailWindow:NativeWindow,IDisposable {
    const int Side=512;const int Half=Side/2;
    readonly IntPtr dc,bmp,old,pixels;
    readonly Bitmap surface;
    readonly Graphics g;
    readonly List<(PointF pos,long tick)> path=new();
    readonly Stopwatch clock=Stopwatch.StartNew();
    bool visible,disposed;
    [DllImport("user32.dll")] static extern IntPtr GetShellWindow();
    [DllImport("user32.dll")] static extern IntPtr GetDesktopWindow();
    [DllImport("user32.dll")] static extern bool IsZoomed(IntPtr window);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr window,System.Text.StringBuilder name,int max);
    long lastCheck=-1000;bool fullScreen;
    Point prev;
    public int Frames{get;private set;}
    public int Errors{get;private set;}
    public int CurrentPointCount=>path.Count;
    public TrailWindow() {
        var cp=new CreateParams{Caption="ION Cursor Trail",X=0,Y=0,Width=Side,Height=Side,Style=unchecked((int)0x80000000),ExStyle=0x80000|0x20|0x80|0x08000000|0x8};
        CreateHandle(cp);
        var screen=Native.GetDC(IntPtr.Zero);
        try{
            dc=Native.CreateCompatibleDC(screen);
            var info=new Native.BITMAPINFO{Size=40,Width=Side,Height=-Side,Planes=1,BitCount=32};
            bmp=Native.CreateDIBSection(screen,ref info,0,out var bits,IntPtr.Zero,0);
            if(dc==IntPtr.Zero||bmp==IntPtr.Zero||bits==IntPtr.Zero)throw new System.ComponentModel.Win32Exception();
            pixels=bits;old=Native.SelectObject(dc,bmp);
            surface=new Bitmap(Side,Side,Side*4,PixelFormat.Format32bppPArgb,bits);
            g=Graphics.FromImage(surface);g.SmoothingMode=SmoothingMode.AntiAlias;g.PixelOffsetMode=PixelOffsetMode.HighQuality;g.CompositingMode=CompositingMode.SourceOver;
        }finally{Native.ReleaseDC(IntPtr.Zero,screen);}
    }
    protected override void WndProc(ref Message m){if(m.Msg==0x84){m.Result=new IntPtr(-1);return;}if(m.Msg==0x21){m.Result=new IntPtr(3);return;}base.WndProc(ref m);}
    private bool IsFullscreen(Point pos){
        var hwnd=Native.GetForegroundWindow();if(hwnd==IntPtr.Zero||hwnd==GetShellWindow()||hwnd==GetDesktopWindow()||IsZoomed(hwnd)||!Native.GetWindowRect(hwnd,out var r))return false;var cls=new System.Text.StringBuilder(128);GetClassName(hwnd,cls,128);if(cls.ToString() is "Progman" or "WorkerW" or "Shell_TrayWnd" or "Shell_SecondaryTrayWnd")return false;
        var b=Screen.FromPoint(pos).Bounds;
        // Only undecorated windows covering the physical monitor; do not obstruct games.
        return (Native.GetWindowLong(hwnd,-16)&0x00C00000)==0 && r.L<=b.Left&&r.T<=b.Top&&r.R>=b.Right&&r.B>=b.Bottom;
    }
    public bool Tick(Settings s){
        var ci=new Native.CURSORINFO{cbSize=Marshal.SizeOf<Native.CURSORINFO>()};
        if(!Native.GetCursorInfo(ref ci)||(ci.flags&1)==0||(ci.flags&2)!=0){Clear();return false;}
        Point p=new(ci.pt.X,ci.pt.Y);
        long now=clock.ElapsedMilliseconds;
        if(now-lastCheck>=250){lastCheck=now;fullScreen=s.SuspendFullscreen && IsFullscreen(p);}
        if(fullScreen&&s.SuspendFullscreen){Clear();return false;}
        return Update(p,now,s);
    }
    float ringX,ringY;long ringTime;bool ringReady;long pulseTime=-1000;bool pressedBefore,pulseWasActive;
    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int key);
    private unsafe void RasterLine(Span<uint> canvas,float ax,float ay,float bx,float by,float ka,float kb,Settings s){
        float vx=bx-ax,vy=by-ay,den=vx*vx+vy*vy;
        float maxR=s.TrailWidth*.5f+1;
        int left=Math.Max(0,(int)Math.Floor(Math.Min(ax,bx)-maxR)),right=Math.Min(Side-1,(int)Math.Ceiling(Math.Max(ax,bx)+maxR));
        int top=Math.Max(0,(int)Math.Floor(Math.Min(ay,by)-maxR)),bottom=Math.Min(Side-1,(int)Math.Ceiling(Math.Max(ay,by)+maxR));
        var col=s.Color;
        for(int y=top;y<=bottom;y++)for(int x=left;x<=right;x++){
            float dx=x+.5f-ax,dy=y+.5f-ay;
            float t=den>0.0001f?Math.Clamp((dx*vx+dy*vy)/den,0,1):0;
            float qx=dx-t*vx,qy=dy-t*vy;
            float k=Math.Clamp(ka+(kb-ka)*t,0,1);
            float radius=.5f*s.TrailWidth*(.16f+.84f*MathF.Sqrt(k));
            float cover=Math.Clamp(radius+.5f-MathF.Sqrt(qx*qx+qy*qy),0,1);
            int alpha=(int)(235*k*k*cover);
            int i=y*Side+x;if(alpha<=(canvas[i]>>24))continue;
            canvas[i]=((uint)alpha<<24)|((uint)(col.R*alpha/255)<<16)|((uint)(col.G*alpha/255)<<8)|(uint)(col.B*alpha/255);
        }
    }
    private unsafe bool Orbit(Point p,long now,Settings s){
        float dt=ringReady?Math.Clamp(now-ringTime,1,80):16;ringTime=now;
        if(!ringReady||Math.Abs(ringX-p.X)>Half-30||Math.Abs(ringY-p.Y)>Half-30){ringX=p.X;ringY=p.Y;ringReady=true;}
        float oldX=ringX,oldY=ringY;
        float tau=14+s.TrailMilliseconds*.065f+s.Smoothness*2.7f;
        float step=1-MathF.Exp(-dt/tau);ringX+=(p.X-ringX)*step;ringY+=(p.Y-ringY)*step;
        float dxLag=p.X-ringX,dyLag=p.Y-ringY;float lag=MathF.Sqrt(dxLag*dxLag+dyLag*dyLag);float cap=22+s.PointerSize*.4f;if(lag>cap){ringX=p.X-dxLag*cap/lag;ringY=p.Y-dyLag*cap/lag;}bool pressed=(GetAsyncKeyState(1)&0x8000)!=0||(GetAsyncKeyState(2)&0x8000)!=0;if(pressed&&!pressedBefore)pulseTime=now;pressedBefore=pressed;float progress=Math.Clamp((now-pulseTime)/210f,0,1);float pulse=progress<1?MathF.Sin(MathF.PI*progress)*4.5f:0;bool pulseActive=progress<1;bool force=pulseWasActive!=pulseActive||pressed;pulseWasActive=pulseActive;if(visible&&!force&&!pulseActive&&Math.Abs(oldX-ringX)<.018f&&Math.Abs(oldY-ringY)<.018f)return false;
        int ax=p.X-Half,ay=p.Y-Half;
        var canvas=new Span<uint>((void*)pixels,Side*Side);canvas.Clear();
        float cx=ringX-ax,cy=ringY-ay,radius=7.5f+s.PointerSize*.37f+pulse,thick=Math.Clamp(s.TrailWidth*.42f,.7f,1.8f);var col=s.Color;
        int left=Math.Max(0,(int)(cx-radius-3)),right=Math.Min(Side-1,(int)(cx+radius+3)),top=Math.Max(0,(int)(cy-radius-3)),bottom=Math.Min(Side-1,(int)(cy+radius+3));
        for(int y=top;y<=bottom;y++)for(int x=left;x<=right;x++){
            float dx=x+.5f-cx,dy=y+.5f-cy;
            float cover=Math.Clamp(thick*.5f+.5f-MathF.Abs(MathF.Sqrt(dx*dx+dy*dy)-radius),0,1);
            int a=(int)((135+30*MathF.Sin(MathF.PI*progress))*cover);canvas[y*Side+x]=((uint)a<<24)|((uint)(col.R*a/255)<<16)|((uint)(col.G*a/255)<<8)|(uint)(col.B*a/255);
        }
        return Present(ax,ay);
    }
    public unsafe bool Update(Point p,long now,Settings s){
        if(!s.TrailEnabled){Clear();return false;}
        if(s.Scheme=="ORBIT")return Orbit(p,now,s);
        if(path.Count>0 && (Math.Abs(p.X-prev.X)>Half-15||Math.Abs(p.Y-prev.Y)>Half-15))path.Clear();
        if(path.Count==0||p!=prev){path.Add((p,now));prev=p;}
        int life=s.TrailMilliseconds;
        while(path.Count>1&&(now-path[1].tick>life||Math.Abs(path[0].pos.X-p.X)>Half-8||Math.Abs(path[0].pos.Y-p.Y)>Half-8))path.RemoveAt(0);
        if(path.Count<2||now-path[^1].tick>=life){Hide();path.Clear();path.Add((p,now));return false;}
        var smooth=new List<(PointF pos,double tick)>(path.Count);foreach(var q in path)smooth.Add((q.pos,q.tick));
        for(int pass=0;pass<s.Smoothness&&smooth.Count>2;pass++){
            var next=new List<(PointF pos,double tick)>(smooth.Count*2);next.Add(smooth[0]);
            for(int j=0;j<smooth.Count-1;j++){
                var a=smooth[j];var b=smooth[j+1];
                next.Add((new PointF(a.pos.X*.75f+b.pos.X*.25f,a.pos.Y*.75f+b.pos.Y*.25f),a.tick*.75+b.tick*.25));
                next.Add((new PointF(a.pos.X*.25f+b.pos.X*.75f,a.pos.Y*.25f+b.pos.Y*.75f),a.tick*.25+b.tick*.75));
            }
            next.Add(smooth[^1]);smooth=next;
        }
        int ax=p.X-Half,ay=p.Y-Half;
        var canvas=new Span<uint>((void*)pixels,Side*Side);canvas.Clear();
        for(int i=1;i<smooth.Count;i++){
            var a=smooth[i-1];var b=smooth[i];
            float ka=(float)(1-(now-a.tick)/life),kb=(float)(1-(now-b.tick)/life);
            if(kb<=0)continue;
            RasterLine(canvas,a.pos.X-ax,a.pos.Y-ay,b.pos.X-ax,b.pos.Y-ay,ka,kb,s);
        }
        return Present(ax,ay);
    }
    private bool Present(int ax,int ay){
        var dest=new Native.POINT(ax,ay);var size=new Native.SIZE(Side,Side);var org=new Native.POINT(0,0);
        var blend=new Native.BLEND{op=0,alpha=255,format=1};
        if(!Native.UpdateLayeredWindow(Handle,IntPtr.Zero,ref dest,ref size,dc,ref org,0,ref blend,2)){Errors++;Hide();return false;}
        if(!visible){Native.SetWindowPos(Handle,new IntPtr(-1),0,0,0,0,0x0013);Native.ShowWindow(Handle,4);visible=true;}
        Frames++;return true;
    }

    public void Hide(){if(visible){Native.ShowWindow(Handle,0);visible=false;}}
    public void Clear(){Hide();path.Clear();ringReady=false;pressedBefore=false;pulseWasActive=false;pulseTime=-1000;}
    public void Dispose(){if(disposed)return;disposed=true;Hide();g.Dispose();surface.Dispose();Native.SelectObject(dc,old);Native.DeleteObject(bmp);Native.DeleteDC(dc);DestroyHandle();}
}
