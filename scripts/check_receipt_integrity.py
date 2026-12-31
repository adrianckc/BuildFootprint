"""Independent manifest oracle; local synthetic files only, no live environment."""
import argparse, hashlib, json, os, pathlib as P, subprocess, tempfile
ap=argparse.ArgumentParser();ap.add_argument("--exe",type=P.Path,default=P.Path("target/release")/("buildfootprint.exe" if os.name=="nt" else "buildfootprint"));ap.add_argument("--temp-parent",type=P.Path);a=ap.parse_args()
exe=a.exe.resolve()
base=("profile.json","before.json")
out=("after.json","receipt.html","share.html","share.json")
allfiles=(*base,"BASELINE.sha256",*out)
def manifest(d,names):
 return "".join(f"{hashlib.sha256((d/n).read_bytes()).hexdigest()}  {n}\n" for n in names).encode()
def invoke(d,ok,msg):
 result=subprocess.run([str(exe),"verify-receipt","--receipt",str(d)],capture_output=True,text=True,encoding="utf8",timeout=5)
 assert (result.returncode==0)==ok,(result.returncode,result.stdout,result.stderr)
 assert msg in result.stdout+result.stderr,(result.stdout,result.stderr)
 return result
with tempfile.TemporaryDirectory(dir=a.temp_parent)as td:
 d=P.Path(td).resolve()
 for n in base:(d/n).write_bytes(json.dumps({"fixture":n}).encode())
 invoke(d,False,"no integrity manifest")
 (d/"BASELINE.sha256").write_bytes(manifest(d,base))
 invoke(d,True,"Baseline: SHA-256")
 original=(d/"before.json").read_bytes();(d/"before.json").write_bytes(original+b" ")
 invoke(d,False,"baseline contents differ");(d/"before.json").write_bytes(original)
 for n in out:(d/n).write_bytes(f"synthetic {n}".encode())
 invoke(d,False,"incomplete or unsealed")
 (d/"RECEIPT.sha256").write_bytes(manifest(d,allfiles))
 invoke(d,True,"Complete receipt: SHA-256")
 snapshot={n:(d/n).read_bytes() for n in (*allfiles,"RECEIPT.sha256")};invoke(d,True,"Complete receipt")
 assert all((d/n).read_bytes()==v for n,v in snapshot.items()),"verification altered evidence"
 (d/"share.html").write_bytes(b"altered local scratch report");invoke(d,False,"completed receipt contents differ")
 (d/"share.html").write_bytes(snapshot["share.html"])
 # Even if a manifest names an unrelated file, verifier recomputes its exact fixed member list.
 (d/"extra.txt").write_text("not a receipt member",encoding="utf8");invoke(d,True,"Complete receipt")
 (d/"RECEIPT.sha256").write_bytes(snapshot["RECEIPT.sha256"]+manifest(d,("extra.txt",)));invoke(d,False,"completed receipt contents differ")
 (d/"RECEIPT.sha256").write_bytes(snapshot["RECEIPT.sha256"])
 missing=d/"missing-receipt";missing.mkdir();invoke(missing,False,"no integrity manifest")
 print("PASS: independent fixed-member SHA-256, legacy/incomplete refusal, baseline+complete tamper detection, extra entries rejected, read-only verification")
