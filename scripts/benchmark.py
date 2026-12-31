"""Measure actual wall time of local snapshot CLI with small and 5k synthetic imports."""
import argparse,json,os,pathlib as P,statistics,subprocess,tempfile,time
ap=argparse.ArgumentParser();ap.add_argument("--exe",type=P.Path,default=P.Path("target/release/buildfootprint.exe"));ap.add_argument("--temp-parent",type=P.Path);ap.add_argument("--runs",type=int,default=25);a=ap.parse_args()
exe=a.exe.resolve()
def summarize(samples):
 s=sorted(samples);return {"samples":len(s),"median_ms":round(statistics.median(s),2),"p95_ms":round(s[min(len(s)-1,(95*len(s)+99)//100-1)],2)}
def timed(args):
 start=time.perf_counter();subprocess.run([str(exe),*map(str,args)],stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,check=True,timeout=15);return (time.perf_counter()-start)*1000
if os.name!="nt":raise SystemExit("Native Windows snapshots only")
with tempfile.TemporaryDirectory(dir=a.temp_parent)as d:
 w=P.Path(d).resolve();b=w/"synthetic-buildx.jsonl"
 b.write_text("\n".join(json.dumps({"ID":f"record-{i}","Size":i+1,"Shared":i%2==0}) for i in range(5000)),encoding="utf8")
 root=P.Path(__file__).resolve().parents[1]
 def run_mode(key,extra):
  samples=[]
  for i in range(a.runs):samples.append(timed(["snapshot","--disk",w.anchor,"--scope","benchmark","--out",w/f"{key}-{i}.json",*extra]))
  return samples
 host=run_mode("host",[]);imports=run_mode("with-import",["--engine-json",root/"examples/engine-modern.json","--engine-id","fixture","--engine-api","1.57","--engine-store","containerd","--buildx-json",b,"--builder-id","fixture-builder"])
 report=[timed(["diff","--before",w/"host-0.json","--after",w/"host-1.json","--format","html"])for _ in range(a.runs)]
 expected_sum=sum(range(1,5001))
 snap=json.loads((w/"with-import-0.json").read_text())
 assert snap["builder"]["records"]==5000 and snap["builder"]["private_bytes"]+snap["builder"]["shared_bytes"]==expected_sum
 print(json.dumps({"host":summarize(host),"host_with_5000_buildx_records":summarize(imports),"html_report":summarize(report),"fixture_bytes":b.stat().st_size},indent=2))
