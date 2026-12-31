"""Black-box acceptance, independent of the Rust model. Reads only synthetic files and the temp volume's available bytes."""
import argparse, json, os, pathlib, shutil, subprocess, tempfile, time
from html.parser import HTMLParser
P=pathlib.Path
parser=argparse.ArgumentParser()
parser.add_argument("--exe", type=P, default=P("target/release")/("buildfootprint.exe" if os.name=="nt" else "buildfootprint"))
parser.add_argument("--temp-parent", type=P)
args=parser.parse_args()
exe=args.exe.resolve()
root=P(__file__).resolve().parents[1]
count=0
def run(*a,ok=True):
 global count
 p=subprocess.run([str(exe),*map(str,a)],capture_output=True,encoding="utf8",errors="replace",timeout=15)
 assert (p.returncode==0)==ok,(a,p.returncode,p.stdout,p.stderr)
 count+=1
 return p.stdout
class Tags(HTMLParser):
 def __init__(self):super().__init__();self.tags=[]
 def handle_starttag(self,t,attrs): self.tags.append(t)
def read(p):return json.loads(p.read_text(encoding="utf8"))
def write(p,data):p.write_text(json.dumps(data),encoding="utf8")
def results(obj):return {r["key"]:r["change"] for r in obj["rows"]}
with tempfile.TemporaryDirectory(dir=args.temp_parent) as td:
 t=P(td); os.chdir(t)
 demo=json.loads(run("demo","--format","json"))
 assert {k:v for k,v in results(demo).items() if not k.startswith(("engine_image_","engine_container_","engine_volume_","engine_cache_"))}==dict(host_free=-805306368,vhd_length=536870912,vhd_alloc=536870912,engine_layers=268435456,engine_images=1,engine_shared=1,engine_summary_approx=None,buildx_private=134217728,buildx_shared=134217728,buildx_records=4)
 run("demo","--format","html","--out","sample.html");html=P("sample.html").read_text(encoding="utf8");tags=Tags();tags.feed(html)
 assert tags.tags.count("table")==5 and "SYNTHETIC EXAMPLE" in html and not {"img","script","iframe","link"}.intersection(tags.tags)
 run("demo","--out","sample.html",ok=False);assert P("sample.html").read_text(encoding="utf8")==html
 before=read(root/"examples/before.json");after=read(root/"examples/after.json");write(P("before.json"),before)
 after["engine"]["scope"]="other-engine";after["builder"]=None;after["vhd"]["identity"]="replaced";write(P("changed.json"),after)
 r=results(json.loads(run("diff","--before","before.json","--after","changed.json","--format","json")))
 assert r["host_free"]==-805306368 and all(v is None for k,v in r.items() if k!="host_free")
 after["scope"]="other";write(P("changed.json"),after);run("diff","--before","before.json","--after","changed.json",ok=False)
 run("diff","--before","before.json","--after","before.json",ok=False)
 after["scope"]=before["scope"];after["free_bytes"]=2**64-1;write(P("changed.json"),after);run("diff","--before","before.json","--after","changed.json",ok=False)
 run("prune",ok=False);run("compact",ok=False);run("live-capture",ok=False);run("verify-receipt","--receipt",t,ok=False)
 modern=json.loads(run("engine-import","--input",root/"examples/engine-modern.json","--engine-id","local","--engine-api","1.57","--engine-store","containerd"))
 assert modern["modern"]["image"]["bytes"]==400000000 and modern["modern"]["cache"]["bytes"]==3000 and modern["modern"]["volume"] is None
 transitional=json.loads(run("engine-import","--input",root/"examples/engine-transition.json","--engine-id","old","--engine-api","1.52","--engine-store","classic"))
 assert transitional["modern"]["transitional"] and transitional["modern"]["image"]["bytes"]==500000000 and transitional["layers_size"] is None
 mixed=json.loads(run("engine-import","--input",root/"examples/engine-transition.json","--engine-id","old","--engine-api","1.57","--engine-store","classic"))
 assert mixed["modern"]==transitional["modern"] and mixed["layers_size"] is None
 run("engine-import","--input",root/"examples/engine.json","--engine-id","old","--engine-api","1.57","--engine-store","classic",ok=False)
 run("engine-import","--input",root/"examples/engine-modern.json","--engine-id","local","--engine-api","1.47","--engine-store","classic",ok=False)
 buildx=json.loads(run("buildx-import","--input",root/"examples/buildx.jsonl","--builder-id","local"))
 assert buildx["private_bytes"]==104857600 and buildx["shared_bytes"]==31457280 and buildx["records"]==2 and not buildx["rounded"]
 P("rounded-buildx.jsonl").write_text('{"ID":"a","Size":"33.55MB","Shared":false}\n{"ID":"b","Size":"12.5kB","Shared":true}',encoding="utf8")
 rounded=json.loads(run("buildx-import","--input","rounded-buildx.jsonl","--builder-id","local"))
 assert rounded["private_bytes"]==33550000 and rounded["shared_bytes"]==12500 and rounded["rounded"]

 redacted=json.loads(run("demo","--format","json","--redact","yes"))
 assert redacted["scope"] is None and redacted["before_unix_ms"] is None and redacted["after_unix_ms"] is None

 if os.name=="nt":
  disk=str(t.anchor)
  def snap(out,*extra,ok=True):return run("snapshot","--disk",disk,"--scope","native-smoke","--out",out,*extra,ok=ok)
  f=t/"fixture.vhdx";f.write_bytes(b"regular test file, NOT a mounted VHD"*80)
  lo=shutil.disk_usage(t).free;snap("s1.json","--vhd",f,"--engine-json",root/"examples/engine.json","--engine-id","local","--buildx-json",root/"examples/buildx.jsonl","--builder-id","chosen")
  a=read(t/"s1.json"); assert a["origin"]=="windows" and a["disk_id"] and abs(a["free_bytes"]-lo)<256*2**20
  assert a["vhd"]["length"]==f.stat().st_size and a["vhd"]["allocated"] is not None and a["vhd"]["identity"]
  assert a["engine"]["images"]==2 and a["engine"]["with_shared"]==2 and a["engine"]["layers_size"]==314572800
  assert a["builder"]["private_bytes"]==104857600 and a["builder"]["shared_bytes"]==31457280
  discards=["synthetic-a","private record","fixture.vhdx",str(t)];assert all(s not in (t/"s1.json").read_text() for s in discards)
  time.sleep(.03);old=f.stat().st_size
  with f.open("ab") as out:out.write(bytes(65536))
  snap("s2.json","--vhd",f,"--engine-json",root/"examples/engine-summary.jsonl","--engine-id","local")
  b=read(t/"s2.json");assert b["vhd"]["length"]==old+65536 and b["vhd"]["allocated"]>=a["vhd"]["allocated"]
  assert b["engine"]["cli_approx_bytes"]==314600000 and b["engine"]["layers_size"] is None
  rows=results(json.loads(run("diff","--before","s1.json","--after","s2.json","--format","json")))
  assert rows["vhd_length"]==65536 and rows["engine_layers"] is None and rows["engine_summary_approx"] is None and rows["buildx_private"] is None
  snap("s3.json","--vhd",t/"missing.vhdx");c=read(t/"s3.json");assert c["engine"] is None and c["builder"] is None and c["vhd"]["length"] is None
  # Mark only a newly created synthetic file sparse. This is never an installed
  # distribution; a directory-local test fixture is the only mutation here.
  import ctypes, msvcrt
  from ctypes import wintypes as W
  K=ctypes.WinDLL("kernel32",use_last_error=True);io=K.DeviceIoControl
  io.argtypes=[W.HANDLE,W.DWORD,W.LPVOID,W.DWORD,W.LPVOID,W.DWORD,ctypes.POINTER(W.DWORD),W.LPVOID];io.restype=W.BOOL
  sp=t/"sparse-fixture.vhdx"
  with sp.open("w+b") as raw:
   done=W.DWORD();supported=io(msvcrt.get_osfhandle(raw.fileno()),0x900c4,None,0,None,0,ctypes.byref(done),None)
   if supported:
    raw.seek(4*2**20-1);raw.write(b"X")
  if supported:
   getsize=K.GetCompressedFileSizeW;getsize.argtypes=[W.LPCWSTR,ctypes.POINTER(W.DWORD)];getsize.restype=W.DWORD
   high=W.DWORD();low=getsize(str(sp),ctypes.byref(high));expected=(high.value<<32)+low
   snap("sparse.json","--vhd",sp);data=read(t/"sparse.json")["vhd"]
   assert data["length"]==4*2**20 and data["allocated"]==expected and expected<data["length"],(data,expected)
   print("PASS: native sparse length and allocated bytes independently checked")
  else:print("SKIP: scratch filesystem did not support a sparse fixture")
  snap("s4.json");assert read(t/"s4.json")["vhd"] is None
  snap("s4.json",ok=False);snap("broken.json","--engine-json",root/"examples/engine.json",ok=False)
  snap("broken.json","--vhd",r"\\example.invalid\no-share\test.vhdx",ok=False);assert not (t/"broken.json").exists()
  snap(r"NUL",ok=False);snap("bad:alternate",ok=False)
 else:
  run("snapshot","--disk","/","--scope","test","--out","no.json",ok=False);assert not P("no.json").exists()
 os.chdir(root)
print(f"PASS: {count} CLI invocations; golden differences, report structure, scope and output guards; "+("real Windows host + ordinary synthetic VHD-named file; no live Docker/WSL." if os.name=="nt" else "portable diff/demo; Windows capture correctly unavailable."))
