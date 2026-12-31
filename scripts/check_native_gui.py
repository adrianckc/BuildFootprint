"""Independent Windows interaction smoke using only the launched application's handles."""
import argparse, ctypes as C, hashlib, json, os, pathlib as P, subprocess, tempfile, time
from ctypes import wintypes as W
ap=argparse.ArgumentParser(); ap.add_argument("--exe",type=P.Path,default=P.Path("target/release/buildfootprint.exe"));ap.add_argument("--temp-parent",type=P.Path);a=ap.parse_args()
if os.name!="nt":raise SystemExit("Windows only")
root=P.Path(__file__).resolve().parents[1];exe=a.exe.resolve();u=C.WinDLL("user32",use_last_error=True)
LP=C.c_ssize_t; WP=C.c_size_t; RES=C.c_size_t
F=C.WINFUNCTYPE(W.BOOL,W.HWND,LP)
u.EnumWindows.argtypes=[F,LP];u.EnumWindows.restype=W.BOOL
u.GetWindowThreadProcessId.argtypes=[W.HWND,C.POINTER(W.DWORD)];u.GetWindowThreadProcessId.restype=W.DWORD
u.GetDlgItem.argtypes=[W.HWND,C.c_int];u.GetDlgItem.restype=W.HWND
u.SendMessageTimeoutW.argtypes=[W.HWND,W.UINT,WP,LP,W.UINT,W.UINT,C.POINTER(RES)];u.SendMessageTimeoutW.restype=LP
u.PostMessageW.argtypes=[W.HWND,W.UINT,WP,LP];u.PostMessageW.restype=W.BOOL
def msg(hwnd,kind,w=0,l=0):
 r=RES();assert u.SendMessageTimeoutW(hwnd,kind,w,l,2,4000,C.byref(r)),("GUI message timeout",kind);return r.value
def control(hwnd,id):
 h=u.GetDlgItem(hwnd,id);assert h,("Missing input",id);return h
def set_edit(hwnd,id,value):
 b=C.create_unicode_buffer(str(value));msg(control(hwnd,id),0xc,0,C.addressof(b))
def get_edit(hwnd,id):
 b=C.create_unicode_buffer(32768);msg(control(hwnd,id),0xd,len(b),C.addressof(b));return b.value
def click(hwnd,id):
 # BM_CLICK dispatched to the actual button, not simulated application logic.
 msg(control(hwnd,id),0xf5);time.sleep(.05)
def wait_window(proc):
 deadline=time.monotonic()+8
 while time.monotonic()<deadline:
  found=[]
  @F
  def scan(h,l):
   pid=W.DWORD();u.GetWindowThreadProcessId(h,C.byref(pid))
   if pid.value==proc.pid and u.GetDlgItem(h,230):found.append(h)
   return True
  u.EnumWindows(scan,0)
  if found:return found[0]
  if proc.poll() is not None:raise AssertionError("GUI exited before visible controls")
  time.sleep(.1)
 raise AssertionError("GUI window not found")
def start(work):
 p=subprocess.Popen([str(exe),"gui","--workspace",str(work)],creationflags=subprocess.CREATE_NO_WINDOW)
 try:return p,wait_window(p)
 except BaseException:
  p.terminate();p.wait(timeout=4);raise
def close(p,h):
 if p.poll() is None:
  u.PostMessageW(h,0x10,0,0)
  try:assert p.wait(timeout=5)==0
  except BaseException:p.terminate();p.wait(timeout=4);raise
def status(h):return get_edit(h,230)
with tempfile.TemporaryDirectory(dir=a.temp_parent) as tmp:
 work=P.Path(tmp).resolve();f=work/"synthetic.vhdx";f.write_bytes(b"X"*4096)
 p,h=start(work)
 try:
  set_edit(h,201,"private-test-alias");set_edit(h,202,work.anchor);set_edit(h,203,f)
  set_edit(h,204,root/"examples/engine-modern.json");set_edit(h,205,"local-test-engine");set_edit(h,206,"1.57");set_edit(h,207,"containerd")
  click(h,100);assert "Saved" in status(h),status(h);assert (work/"profile-private-test-alias.json").is_file()
  click(h,100);assert "not completed" in status(h),status(h)
  click(h,102);assert "Baseline recorded" in status(h),status(h)
  id=get_edit(h,220);d=work/id;assert (d/"before.json").is_file();assert get_edit(h,204)=="" and get_edit(h,208)==""
  baseline=json.loads((d/"before.json").read_text(encoding="utf8"));assert baseline["engine"]["modern"]["image"]["bytes"]==400000000
  expected="".join(f"{hashlib.sha256((d/n).read_bytes()).hexdigest()}  {n}\n" for n in ("profile.json","before.json")).encode()
  assert (d/"BASELINE.sha256").read_bytes()==expected
  click(h,106);assert "Baseline: SHA-256" in status(h),status(h)

 finally:close(p,h)
 # Real reopen, history, resume, fresh capture and independent diff evidence.
 with f.open("ab") as out:out.write(b"B"*65536)
 p,h=start(work)
 try:
  click(h,105);assert id in status(h) and "baseline present" in status(h),status(h)
  saved_before=(d/"before.json").read_bytes()
  (d/"before.json").write_bytes(saved_before+b" ")
  set_edit(h,220,id);click(h,104);assert "baseline contents differ" in status(h),status(h)
  (d/"before.json").write_bytes(saved_before)
  set_edit(h,220,id);click(h,104);assert "restored" in status(h) and get_edit(h,203)==str(f),status(h)
  set_edit(h,201,"changed-alias");click(h,103);assert "profile changed" in status(h),status(h)
  click(h,104);assert get_edit(h,201)=="private-test-alias"
  fresh=json.loads((root/"examples/engine-modern.json").read_text());fresh["ImageUsage"]["TotalSize"]+=12345
  after_export=work/"fresh-engine.json";after_export.write_text(json.dumps(fresh),encoding="utf8");
  set_edit(h,204,after_export);click(h,103);assert "Completed" in status(h),status(h)
  share=json.loads((d/"share.json").read_text(encoding="utf8"));row={r["key"]:r for r in share["rows"]}
  assert row["vhd_length"]["change"]==65536 and row["engine_image_total_bytes"]["change"]==12345
  assert share["scope"] is None and share["before_unix_ms"] is None and share["after_unix_ms"] is None
  for name in ["share.json","share.html"]:
   payload=(d/name).read_text(encoding="utf8")
   assert "private-test-alias" not in payload and "local-test-engine" not in payload and str(work) not in payload
  full=(d/"after.json").read_bytes();click(h,103);assert "already finished" in status(h);assert full==(d/"after.json").read_bytes()
  expected="".join(f"{hashlib.sha256((d/n).read_bytes()).hexdigest()}  {n}\n" for n in ("profile.json","before.json","BASELINE.sha256","after.json","receipt.html","share.html","share.json")).encode()
  assert (d/"RECEIPT.sha256").read_bytes()==expected
  click(h,106);assert "Complete receipt: SHA-256" in status(h),status(h)
  saved_share=(d/"share.html").read_bytes();(d/"share.html").write_bytes(saved_share+b"!")
  click(h,106);assert "completed receipt contents differ" in status(h),status(h)
  assert (d/"share.html").read_bytes()==saved_share+b"!"
  (d/"share.html").write_bytes(saved_share)
  click(h,106);assert "Complete receipt: SHA-256" in status(h),status(h)
  click(h,105);assert "saved outputs" in status(h)
 finally:close(p,h)
print("PASS: native Win32 Save + overwrite guard, Start, fresh export clearing, Close/Reopen, History, Resume, scope conflict, Finish, independent +65,536 VHD and +12,345 modern Engine bytes, redaction, double-finish guard, real manifest hashes and GUI verification, baseline and report tamper refusal.")
