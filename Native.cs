using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using System.Text.Json;

internal static class Native {
    [DllImport("winmm.dll")] internal static extern uint timeBeginPeriod(uint period);
    [DllImport("winmm.dll")] internal static extern uint timeEndPeriod(uint period);
    [StructLayout(LayoutKind.Sequential)] internal struct POINT { public int X,Y; public POINT(int x,int y){X=x;Y=y;} }
    [StructLayout(LayoutKind.Sequential)] internal struct SIZE { public int X,Y; public SIZE(int x,int y){X=x;Y=y;} }
    [StructLayout(LayoutKind.Sequential)] internal struct CURSORINFO { public int cbSize,flags; public IntPtr hCursor; public POINT pt; }
    [StructLayout(LayoutKind.Sequential)] internal struct ICONINFO { [MarshalAs(UnmanagedType.Bool)] public bool fIcon; public uint xHotspot,yHotspot; public IntPtr mask,color; }
    [StructLayout(LayoutKind.Sequential, Pack=1)] internal struct BLEND { public byte op,flags,alpha,format; }
    [StructLayout(LayoutKind.Sequential)] internal struct BITMAPINFO { public uint Size; public int Width,Height; public ushort Planes,BitCount; public uint Compression,SizeImage; public int XPPM,YPPM; public uint ClrUsed,ClrImportant; }
    [DllImport("user32.dll", SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool GetCursorInfo(ref CURSORINFO ci);
    [DllImport("user32.dll", SetLastError=true)] internal static extern IntPtr CreateIconIndirect(ref ICONINFO info);
    [DllImport("user32.dll", SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool GetIconInfo(IntPtr icon,out ICONINFO info);
    [DllImport("user32.dll")] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool DestroyIcon(IntPtr h);
    [DllImport("user32.dll")] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool DestroyCursor(IntPtr h);
    [DllImport("user32.dll", SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool SetSystemCursor(IntPtr h,uint id);
    [DllImport("user32.dll", SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool SystemParametersInfo(uint action,uint param,IntPtr ptr,uint flags);
    [DllImport("user32.dll")] internal static extern int GetSystemMetrics(int index);
    [DllImport("user32.dll")] internal static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32.dll")] internal static extern int ReleaseDC(IntPtr hwnd,IntPtr dc);
    [DllImport("gdi32.dll")] internal static extern IntPtr CreateCompatibleDC(IntPtr dc);
    [DllImport("gdi32.dll")] internal static extern bool DeleteDC(IntPtr dc);
    [DllImport("gdi32.dll")] internal static extern IntPtr SelectObject(IntPtr dc,IntPtr obj);
    [DllImport("gdi32.dll")] internal static extern bool DeleteObject(IntPtr obj);
    [DllImport("gdi32.dll",SetLastError=true)] internal static extern IntPtr CreateDIBSection(IntPtr dc,ref BITMAPINFO info,uint usage,out IntPtr bits,IntPtr section,uint offset);
    [DllImport("user32.dll",SetLastError=true)] [return:MarshalAs(UnmanagedType.Bool)] internal static extern bool UpdateLayeredWindow(IntPtr hwnd,IntPtr screen,ref POINT dest,ref SIZE size,IntPtr src,ref POINT origin,uint key,ref BLEND blend,uint flags);
    [DllImport("user32.dll")] internal static extern bool ShowWindow(IntPtr wnd,int cmd);
    [DllImport("user32.dll")] internal static extern bool SetWindowPos(IntPtr wnd,IntPtr after,int x,int y,int w,int h,uint flags);
    [DllImport("user32.dll")] internal static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] internal static extern bool GetWindowRect(IntPtr hwnd,out RECT rect);
    [StructLayout(LayoutKind.Sequential)] internal struct RECT { public int L,T,R,B; }
    [DllImport("user32.dll")] internal static extern int GetWindowLong(IntPtr wnd,int index);
}
