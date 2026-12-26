using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Windows.Forms;
using System.Diagnostics;
using System.Runtime.InteropServices;

internal sealed class RoundedSurface:Panel {
    public RoundedSurface(){BackColor=Theme.Panel;SetStyle(ControlStyles.UserPaint|ControlStyles.AllPaintingInWmPaint|ControlStyles.OptimizedDoubleBuffer,true);}
    protected override void OnPaintBackground(PaintEventArgs e){var g=e.Graphics;g.Clear(Parent?.BackColor??Theme.Bg);g.SmoothingMode=SmoothingMode.AntiAlias;using var path=Theme.Round(new RectangleF(1,1,Width-3,Height-3),14);using var b=new SolidBrush(Theme.Panel);using var p=new Pen(Color.FromArgb(43,53,68));g.FillPath(b,path);g.DrawPath(p,path);}
}
internal sealed class ChromeButton:Button {
    bool hover;readonly bool close;
    public ChromeButton(string name,bool closeButton){AccessibleName=name;close=closeButton;TabStop=true;Cursor=Cursors.Hand;FlatStyle=FlatStyle.Flat;FlatAppearance.BorderSize=0;SetStyle(ControlStyles.UserPaint|ControlStyles.AllPaintingInWmPaint|ControlStyles.OptimizedDoubleBuffer,true);}
    protected override void OnMouseEnter(EventArgs e){hover=true;Invalidate();base.OnMouseEnter(e);}
    protected override void OnMouseLeave(EventArgs e){hover=false;Invalidate();base.OnMouseLeave(e);}
    protected override void OnPaint(PaintEventArgs e){var g=e.Graphics;g.Clear(Parent?.BackColor??Theme.Bg);g.SmoothingMode=SmoothingMode.AntiAlias;using var path=Theme.Round(new RectangleF(2,2,Width-4,Height-4),9);using var fill=new SolidBrush(hover?(close?Color.FromArgb(92,35,48):Theme.Tile):Color.FromArgb(21,25,33));g.FillPath(fill,path);using var p=new Pen(hover?Color.White:Theme.Muted,1.8f){StartCap=LineCap.Round,EndCap=LineCap.Round};float x=Width/2f,y=Height/2f;if(close){g.DrawLine(p,x-5,y-5,x+5,y+5);g.DrawLine(p,x-5,y+5,x+5,y-5);}else g.DrawLine(p,x-6,y+2,x+6,y+2);}
}
internal sealed class SchemeList:Control {
    public List<Pack> Items{get;}=new();
    public event EventHandler? SelectedIndexChanged;
    int selected=-1,first=0,hover=-1;
    const int Row=32;
    readonly Font nameFont=Theme.Font(10,FontStyle.Bold),kindFont=Theme.Font(7.5f);
    public SchemeList(){SetStyle(ControlStyles.UserPaint|ControlStyles.OptimizedDoubleBuffer|ControlStyles.AllPaintingInWmPaint,true);TabStop=true;Cursor=Cursors.Hand;AccessibleName="Каталог курсоров";BackColor=Theme.Panel;}
    public int SelectedIndex{get=>selected;set{int n=Items.Count==0?-1:Math.Clamp(value,0,Items.Count-1);if(n==selected){Invalidate();return;}selected=n;EnsureVisible();Invalidate();SelectedIndexChanged?.Invoke(this,EventArgs.Empty);}}
    public Pack? SelectedItem=>selected>=0&&selected<Items.Count?Items[selected]:null;
    int Rows=>Math.Max(1,Height/Row);
    int MaxFirst=>Math.Max(0,Items.Count-Rows);
    void EnsureVisible(){if(selected<first)first=selected;if(selected>=first+Rows)first=selected-Rows+1;first=Math.Clamp(first,0,MaxFirst);}
    protected override void OnMouseWheel(MouseEventArgs e){first=Math.Clamp(first-Math.Sign(e.Delta)*2,0,MaxFirst);Invalidate();base.OnMouseWheel(e);}
    protected override void OnMouseDown(MouseEventArgs e){base.OnMouseDown(e);Focus();if(e.X>=Width-12&&MaxFirst>0){first=Math.Clamp((int)Math.Round(e.Y/(double)Math.Max(1,Height-1)*MaxFirst),0,MaxFirst);Invalidate();return;}int hit=first+e.Y/Row;if(hit<Items.Count)SelectedIndex=hit;}
    protected override void OnMouseMove(MouseEventArgs e){int i=first+e.Y/Row;if(i!=hover){hover=i;Invalidate();}base.OnMouseMove(e);}
    protected override void OnMouseLeave(EventArgs e){hover=-1;Invalidate();base.OnMouseLeave(e);}
    protected override bool IsInputKey(Keys k)=>k is Keys.Up or Keys.Down or Keys.Home or Keys.End||base.IsInputKey(k);
    protected override void OnKeyDown(KeyEventArgs e){if(e.KeyCode is Keys.Up or Keys.Down or Keys.Home or Keys.End){SelectedIndex=e.KeyCode switch{Keys.Home=>0,Keys.End=>Items.Count-1,Keys.Up=>SelectedIndex-1,_=>SelectedIndex+1};e.Handled=true;}else base.OnKeyDown(e);}
    protected override void OnPaint(PaintEventArgs e){
        var g=e.Graphics;g.SmoothingMode=SmoothingMode.AntiAlias;g.Clear(BackColor);
        first=Math.Clamp(first,0,MaxFirst);
        for(int i=first;i<Math.Min(Items.Count,first+Rows);i++){
            int y=(i-first)*Row;bool active=i==selected;
            using var shape=Theme.Round(new RectangleF(1,y+1,Width-14,Row-3),7);
            using var b=new SolidBrush(active?Color.FromArgb(31,63,64):hover==i?Theme.Tile:Color.FromArgb(25,31,42));
            g.FillPath(b,shape);
            if(active){using var edge=new Pen(Theme.Accent,1);g.DrawPath(edge,shape);}
            Color dot=Items[i].Name=="ION"?Theme.Accent:Items[i].Name=="ORBIT"?Color.FromArgb(244,205,127):Theme.Muted;
            using(var br=new SolidBrush(dot))g.FillEllipse(br,10,y+13,7,7);
            TextRenderer.DrawText(g,Items[i].Name,nameFont,new Rectangle(24,y+2,Width-110,Row-4),active?Theme.Accent:Theme.Text,TextFormatFlags.VerticalCenter|TextFormatFlags.EndEllipsis);
            TextRenderer.DrawText(g,Items[i].Kind switch {"СИСТЕМНЫЙ"=>"WINDOWS","УСТАНОВЛЕН"=>"СХЕМА","ОБНАРУЖЕНА"=>"ТЕКУЩАЯ",_=>Items[i].Kind},kindFont,new Rectangle(Width-89,y+2,70,Row-4),Theme.Muted,TextFormatFlags.VerticalCenter|TextFormatFlags.Right|TextFormatFlags.EndEllipsis);
        }
        if(MaxFirst>0){using var track=new SolidBrush(Color.FromArgb(43,51,65));g.FillRectangle(track,Width-7,1,3,Height-2);float size=Math.Max(22,Height*Rows/(float)Items.Count),top=(Height-size)*first/MaxFirst;using var thumb=new SolidBrush(Theme.Muted);using var p=Theme.Round(new RectangleF(Width-8,top,5,size),2.5f);g.FillPath(thumb,p);}
    }
    protected override void Dispose(bool disposing){if(disposing){nameFont.Dispose();kindFont.Dispose();}base.Dispose(disposing);}
}
internal sealed class MotionPreview:Control {
    public Settings View=new();public Pack? Pack;
    readonly Stopwatch clock=Stopwatch.StartNew();readonly List<(PointF pos,long tick)> path=new();
    readonly Font tag=Theme.Font(8.5f,FontStyle.Bold),body=Theme.Font(8);
    PointF ring;long last=0;Bitmap? cursor;string cursorKey="";
    public MotionPreview(){AccessibleName="Живой предпросмотр эффекта";SetStyle(ControlStyles.UserPaint|ControlStyles.AllPaintingInWmPaint|ControlStyles.OptimizedDoubleBuffer,true);}
    public void Restart(){path.Clear();last=0;Invalidate();}
    protected override void OnPaint(PaintEventArgs e){
        var g=e.Graphics;g.SmoothingMode=SmoothingMode.AntiAlias;g.Clear(Parent?.BackColor??Theme.Panel);
        using var shape=Theme.Round(new RectangleF(1,1,Width-3,Height-3),10);using var bg=new SolidBrush(Color.FromArgb(13,18,26));using var outline=new Pen(Color.FromArgb(52,69,82));g.FillPath(bg,shape);g.DrawPath(outline,shape);
        TextRenderer.DrawText(g,"ЖИВОЕ ПРЕВЬЮ",tag,new Rectangle(10,6,117,18),Theme.Muted,TextFormatFlags.EndEllipsis);
        TextRenderer.DrawText(g,View.Scheme=="ORBIT"?"инерция":View.Scheme=="SYSTEM"?"схема Windows":"плавный след",body,new Rectangle(10,28,117,20),Theme.Text,TextFormatFlags.EndEllipsis);
        int start=132,end=Width-25;float mid=(end+start)/2f,amp=Math.Max(8,(end-start)*.42f),cy=Height/2f;
        long now=clock.ElapsedMilliseconds;double t=now/2000.0;
        PointF p=new(mid+amp*MathF.Sin((float)t),cy+12*MathF.Sin((float)(t*2.0)));
        if(path.Count==0||Math.Abs(p.X-path[^1].pos.X)>.3f||Math.Abs(p.Y-path[^1].pos.Y)>.3f)path.Add((p,now));
        var s=View;int life=Math.Max(60,s.TrailMilliseconds*4);while(path.Count>1&&now-path[1].tick>life)path.RemoveAt(0);
        if(last==0)ring=p;float dt=Math.Clamp(now-last,1,100);last=now;float a=1-MathF.Exp(-dt/(50+s.TrailMilliseconds*.47f+s.Smoothness*8));ring=new(ring.X+(p.X-ring.X)*a,ring.Y+(p.Y-ring.Y)*a);
        g.SetClip(new Rectangle(130,3,Math.Max(1,Width-136),Height-6));
        if(s.TrailEnabled&&s.Scheme=="ORBIT"){using var pen=new Pen(Color.FromArgb(135,s.Color),Math.Clamp(s.TrailWidth*.42f,.7f,1.8f));float r=7.5f+s.PointerSize*.37f;g.DrawEllipse(pen,ring.X-r,ring.Y-r,r*2,r*2);}
        else if(s.TrailEnabled&&s.Scheme=="ION"){
            for(int i=1;i<path.Count;i++){float k=Math.Clamp(1-(now-path[i-1].tick)/(float)life,0,1);using var pen=new Pen(Color.FromArgb((int)(220*k*k),s.Color),Math.Max(.35f,s.TrailWidth*k)){StartCap=LineCap.Round,EndCap=LineCap.Round,LineJoin=LineJoin.Round};g.DrawLine(pen,path[i-1].pos,path[i].pos);}
        }
        string key=Pack?.Name+"|"+s.Scheme+"|"+s.Accent+"|"+s.PointerSize+"|"+s.StyleFor("Arrow");if(cursor==null||cursorKey!=key){cursor?.Dispose();cursor=Pack?.Paths.TryGetValue("Arrow",out var f)==true&&File.Exists(f)?Catalog.Preview(f,32):CursorArt.Draw("Arrow",32,s);cursorKey=key;}
        Point hot=CursorArt.Hotspot("Arrow",32,s);g.DrawImageUnscaled(cursor,(int)p.X-hot.X,(int)p.Y-hot.Y);g.ResetClip();
    }
    protected override void Dispose(bool disposing){if(disposing){tag.Dispose();body.Dispose();cursor?.Dispose();}base.Dispose(disposing);}
}

