"""Independent, read-only portable ZIP validation for four candidate tools."""
import argparse, hashlib, json, pathlib, re, stat, zipfile
p=argparse.ArgumentParser()
p.add_argument("zip",type=pathlib.Path)
p.add_argument("--sha256")
a=p.parse_args()
raw_hash=hashlib.file_digest(a.zip.open("rb"),"sha256").hexdigest()
assert a.sha256 is None or raw_hash.lower()==a.sha256.lower(), "SHA-256 mismatch"
forbidden=("C:\\Users\\user", "C:/Users/user", "Documents\\Codex", "Documents/Codex")
bad=[s.encode(enc).lower() for s in forbidden for enc in ("utf-8","utf-16-le","utf-16-be")]
seen=set(); manifest=[]
with zipfile.ZipFile(a.zip) as z:
    assert z.testzip() is None, "CRC failed"
    for f in z.infolist():
        n=f.filename.replace("\\","/")
        assert not n.startswith("/") and not re.match(r"^[A-Za-z]:",n) and all(v not in (".","..") for v in n.split("/")), "unsafe member"
        assert n.casefold() not in seen, "duplicate/case-collision"
        seen.add(n.casefold())
        assert not stat.S_ISLNK(f.external_attr>>16), "symlink"
        if f.is_dir(): continue
        b=z.read(f)
        if any(v in b.lower() for v in bad): raise SystemExit("possible private build path in "+n)
        manifest.append({"name":n,"size":len(b),"sha256":hashlib.sha256(b).hexdigest()})
assert any(m["name"].lower().endswith(".exe") for m in manifest),"missing executable"
print(json.dumps({"zip":a.zip.name,"sha256":raw_hash,"members":manifest,"total_files":len(manifest)},indent=2))
