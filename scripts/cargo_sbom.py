"""Generate a CycloneDX 1.6 inventory of Cargo.lock resolved registry packages.
This documents the resolved dependency set including test/build packages, not proof
of linked runtime components. Non-Cargo components are separately documented.
"""
import argparse, json, pathlib, tomllib, urllib.parse
p=argparse.ArgumentParser()
p.add_argument("--lock",type=pathlib.Path,default=pathlib.Path("Cargo.lock"))
p.add_argument("--manifest",type=pathlib.Path,default=pathlib.Path("Cargo.toml"))
p.add_argument("--output",type=pathlib.Path,required=True)
a=p.parse_args()
lock=tomllib.loads(a.lock.read_text(encoding="utf-8"))
project=tomllib.loads(a.manifest.read_text(encoding="utf-8"))["package"]
def purl(x): return "pkg:cargo/"+urllib.parse.quote(x["name"],safe="")+"@"+urllib.parse.quote(x["version"],safe="")
root={"type":"application","name":project["name"],"version":project["version"],"bom-ref":purl(project),"purl":purl(project)}
components=[]
for pkg in lock["package"]:
    if pkg["name"]==project["name"] and pkg["version"]==project["version"] and "source" not in pkg: continue
    if not pkg.get("source","").startswith("registry+"): raise SystemExit("unknown package source; review "+pkg["name"])
    c={"type":"library","bom-ref":purl(pkg),"name":pkg["name"],"version":pkg["version"],"purl":purl(pkg)}
    if pkg.get("checksum"): c["hashes"]=[{"alg":"SHA-256","content":pkg["checksum"]}]
    components.append(c)
out={"bomFormat":"CycloneDX","specVersion":"1.6","version":1,"metadata":{"component":root,"properties":[{"name":"inventory:scope","value":"Cargo.lock resolved registry packages including dev/build/target-specific dependencies; does not attest linkage or external helper binaries"}]},"components":sorted(components,key=lambda c:c["purl"])}
with a.output.open("x",encoding="utf-8",newline="\n") as f: json.dump(out,f,indent=2); f.write("\n")
