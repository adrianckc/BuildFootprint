"""Own-window UI smoke: native labels, tab order, keyboard button, zoom and theme rendering.
No foreground activation, keyboard injection, desktop capture or display changes.
"""
import argparse, ctypes as C, os, pathlib as P, struct, subprocess, tempfile, time, zlib
from ctypes import wintypes as W
ap=argparse.ArgumentParser();ap.add_argument("--exe",type=P.Path,default=P.Path("target/release/buildfootprint.exe"));ap.add_argument("--temp-parent",type=P.Path);ap.add_argument("--screenshot",type=P.Path);a=ap.parse_args()
if os.name!="nt":raise SystemExit("Windows only")
exe=a.exe.resolve();u=C.WinDLL("user32",use_last_error=True);g=C.WinDLL("gdi32",use_last_error=True)
LP=C.c_ssize_t;WP=C.c_size_t;RES=C.c_size_t; H=W.HWND
F=C.WINFUNCTYPE(W.BOOL,H,LP)
def proto(d,n,args,ret):
 x=getattr(d,n);x.argtypes=args;x.restype=ret;return x
enum=proto(u,"EnumWindows",[F,LP],W.BOOL)
pid_of=proto(u,"GetWindowThreadProcessId",[H,C.POINTER(W.DWORD)],W.DWORD)
dlg=proto(u,"GetDlgItem",[H,C.c_int],H);ctrl_id=proto(u,"GetDlgCtrlID",[H],C.c_int)
send=proto(u,"SendMessageTimeoutW",[H,W.UINT,WP,LP,W.UINT,W.UINT,C.POINTER(RES)],LP)
post=proto(u,"PostMessageW",[H,W.UINT,WP,LP],W.BOOL)
next_tab=proto(u,"GetNextDlgTabItem",[H,H,W.BOOL],H)
dpi=proto(u,"GetDpiForWindow",[H],W.UINT)
rect=proto(u,"GetWindowRect",[H,C.POINTER(W.RECT)],W.BOOL)
printwin=proto(u,"PrintWindow",[H,W.HDC,W.UINT],W.BOOL)
create_dc=proto(g,"CreateCompatibleDC",[W.HDC],W.HDC);delete_dc=proto(g,"DeleteDC",[W.HDC],W.BOOL)
sel_obj=proto(g,"SelectObject",[W.HDC,W.HANDLE],W.HANDLE);delete_obj=proto(g,"DeleteObject",[W.HANDLE],W.BOOL)
class BitmapHeader(C.Structure):
 _fields_=[("size",W.DWORD),("width",W.LONG),("height",W.LONG),("planes",W.WORD),("bits",W.WORD),("compression",W.DWORD),("size_image",W.DWORD),("xpels",W.LONG),("ypels",W.LONG),("colors",W.DWORD),("important",W.DWORD)]
create_dib=proto(g,"CreateDIBSection",[W.HDC,C.POINTER(BitmapHeader),W.UINT,C.POINTER(C.c_void_p),W.HANDLE,W.DWORD],W.HANDLE)
def invoke(h,msg,w=0,l=0):
 r=RES();assert send(h,msg,w,l,2,3000,C.byref(r)),("message timeout",msg);return r.value
def field(h,id):
 child=dlg(h,id);assert child,(id,"missing native control");return child
def text(h):
 b=C.create_unicode_buffer(32768);invoke(h,0xd,len(b),C.addressof(b));return b.value
def coords(h):
 r=W.RECT();assert rect(h,C.byref(r));return r.right-r.left,r.bottom-r.top
def wait_window(p):
 deadline=time.monotonic()+8
 while time.monotonic()<deadline:
  found=[]
  @F
  def scan(h,_):
   pid=W.DWORD();pid_of(h,C.byref(pid))
   if pid.value==p.pid and dlg(h,230):found.append(h)
   return True
  enum(scan,0)
  if found:return found[0]
  if p.poll() is not None:raise AssertionError("GUI process exited")
  time.sleep(.1)
 raise AssertionError("GUI controls not constructed")
def run_gui(lang,theme,zoom):
 p=subprocess.Popen([str(exe),"gui","--lang",lang,"--theme",theme,"--zoom",str(zoom)],creationflags=subprocess.CREATE_NO_WINDOW)
 try:return p,wait_window(p)
 except BaseException:p.terminate();p.wait(timeout=4);raise
def close(p,h):
 if p.poll() is None:
  post(h,0x10,0,0)
  try:assert p.wait(timeout=5)==0
  except BaseException:p.terminate();p.wait(timeout=4);raise
def raster(h):
 x,y=coords(h);need=x*y*4
 assert 0<x<6000 and 0<y<6000 and need<144_000_000
 dc=create_dc(None);assert dc
 hdr=BitmapHeader(C.sizeof(BitmapHeader),x,-y,1,32,0,need,0,0,0,0);bits=C.c_void_p()
 bitmap=create_dib(dc,C.byref(hdr),0,C.byref(bits),None,0);assert bitmap and bits
 old=sel_obj(dc,bitmap)
 try:
  assert printwin(h,dc,2),"PrintWindow failed for own GUI"
  b=C.string_at(bits,need)
 finally:sel_obj(dc,old);delete_obj(bitmap);delete_dc(dc)
 return x,y,b
def png(path,x,y,b):
 def chunk(n,d):return struct.pack(">I",len(d))+n+d+struct.pack(">I",zlib.crc32(n+d)&0xffffffff)
 rows=[]
 for offset in range(0,len(b),x*4):
  src=b[offset:offset+x*4];row=bytearray(x*3);row[0::3]=src[2::4];row[1::3]=src[1::4];row[2::3]=src[0::4];rows.append(b"\x00"+row)
 data=b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",x,y,8,2,0,0,0))+chunk(b"IDAT",zlib.compress(b"".join(rows)))+chunk(b"IEND",b"")
 path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
p,h=run_gui("en","light",100)
try:
 initial=coords(field(h,200));real_dpi=dpi(h);assert real_dpi>=96 and "Workspace" in text(field(h,310))
 tabs=[];child=next_tab(h,None,False)
 while child and ctrl_id(child) not in tabs and len(tabs)<40:
  tabs.append(ctrl_id(child));child=next_tab(h,child,False)
 assert tabs==[*range(200,210),220,*range(100,109),230],tabs
 # Keyboard semantics of actual owner-drawn Windows button and target-only Space.
 toggle=field(h,107)
 assert invoke(toggle,0x87)&0x2000,"native dialog-code is not a button"
 invoke(toggle,0x100,0x20,1);invoke(toggle,0x101,0x20,0xc0000001)
 assert "私人" in text(field(h,310)),"Space did not activate native language button"
 invoke(toggle,0xf5)
 assert "Workspace" in text(field(h,310))
 x,y,b=raster(h);assert b.count(bytes((243,245,238)))>1000,"light palette not rendered"
finally:close(p,h)
p,h=run_gui("zh-HK","dark",150)
try:
 enlarged=coords(field(h,200));assert "私人" in text(field(h,310)) and "開始" in text(field(h,102))
 assert enlarged[0]>=initial[0] and enlarged[1]>=initial[1],(initial,enlarged)
 target_dpi=dpi(h);x,y,b=raster(h);assert b.count(bytes((39,33,22)))>1000,"dark palette not rendered"
 if a.screenshot:png(a.screenshot,x,y,b)
 invoke(field(h,108),0xf5);x,y,b=raster(h);assert b.count(bytes((243,245,238)))>1000,"theme toggle did not repaint"
finally:close(p,h)
print(f"PASS: native 21-tab order, standard button Space, EN/zh-HK switch, own-window light/dark rendering and toggle. Effective monitor DPI {real_dpi}/{target_dpi}; app zoom 100/150; edit dimensions {initial}/{enlarged}. No system DPI changes.")
