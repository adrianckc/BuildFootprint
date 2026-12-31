"""Create verified Windows ZIP from a narrow allow-list; does not upload anything."""
import argparse, hashlib, json, pathlib, subprocess, zipfile
P=pathlib.Path
root=P(__file__).resolve().parents[1]
ap=argparse.ArgumentParser()
ap.add_argument("--exe",type=P,default=root/"target/release/buildfootprint.exe")
ap.add_argument("--output",type=P,default=root/"dist/BuildFootprint-1.0.0-windows-x64.zip")
args=ap.parse_args();exe=args.exe.resolve(); archive=args.output.resolve()
archive.parent.mkdir(parents=True,exist_ok=True)
def digest(b):return hashlib.sha256(b).hexdigest()
sources=["Open BuildFootprint.cmd","CHANGELOG.md","README.md","README.zh-HK.md","LICENSE-MIT","LICENSE-APACHE","THIRD-PARTY.md"]
for d in ("docs","examples","third-party"):
 sources.extend(str(p.relative_to(root).as_posix()) for p in sorted((root/d).rglob("*")) if p.is_file())
files={s:(root/s).read_bytes() for s in sources}
files["buildfootprint.exe"]=exe.read_bytes()
files["sample-legacy-report.html"]=subprocess.run([str(exe),"demo","--format","html"],check=True,capture_output=True,timeout=15).stdout
files["sample-report.html"]=subprocess.run([str(exe),"diff","--before",str(root/"examples/modern-before.json"),"--after",str(root/"examples/modern-after.json"),"--format","html"],check=True,capture_output=True,timeout=15).stdout
files["CONTENTS.sha256"]="".join(f"{digest(v)}  {k}\n" for k,v in sorted(files.items())).encode()
# A rerun writes only to a new destination.
with zipfile.ZipFile(archive,"x") as z:
 for k,v in sorted(files.items()):
  info=zipfile.ZipInfo(k,(2026,1,1,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=0o644<<16
  z.writestr(info,v)
with zipfile.ZipFile(archive) as z:
 assert z.testzip() is None and set(z.namelist())==set(files)
 for n,b in files.items():assert digest(z.read(n))==digest(b)
checksum=digest(archive.read_bytes())
with (archive.parent/(archive.name+".sha256")).open("x",encoding="ascii",newline="\n") as f:f.write(checksum+"  "+archive.name+"\n")
print(json.dumps({"zip":archive.name,"members":len(files),"bytes":archive.stat().st_size,"sha256":checksum},indent=2))
