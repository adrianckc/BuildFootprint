"""Optional Playwright smoke of the synthetic offline report. Use an already-installed browser."""
import argparse, pathlib, subprocess, tempfile
from playwright.sync_api import sync_playwright
P=pathlib.Path
ap=argparse.ArgumentParser()
ap.add_argument("--browser",type=P,required=True,help="explicit existing Chromium/Edge executable")
ap.add_argument("--exe",type=P,required=True)
ap.add_argument("--temp-parent",type=P)
ap.add_argument("--screenshot",type=P,help="optional desktop synthetic receipt screenshot")
a=ap.parse_args()
with tempfile.TemporaryDirectory(dir=a.temp_parent) as folder:
 p=P(folder).resolve()/"report.html"
 root=P(__file__).resolve().parents[1]
 subprocess.run([str(a.exe.resolve()),"diff","--before",str(root/"examples/modern-before.json"),"--after",str(root/"examples/modern-after.json"),"--format","html","--out",str(p)],check=True)
 with sync_playwright() as api:
  browser=api.chromium.launch(headless=True,executable_path=str(a.browser.resolve()),args=["--disable-background-networking","--disable-component-update","--no-first-run"])
  for width,scheme in ((1200,"light"),(390,"light"),(1200,"dark"),(390,"dark")):
   ctx=browser.new_context(viewport={"width":width,"height":980},offline=True,color_scheme=scheme)
   page=ctx.new_page();requests=[];page.on("request",lambda r:requests.append(r.url))
   page.goto(p.as_uri());assert page.title()=="BuildFootprint — storage receipt"
   assert page.locator("table").count()==5 and page.locator("tbody tr").count()==22
   assert page.get_by_text("SYNTHETIC EXAMPLE",exact=False).count()==1
   assert page.get_by_text("-768.00 MiB",exact=True).count()==1
   assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
   assert page.evaluate("getComputedStyle(document.body).backgroundColor")==("rgb(19, 28, 28)" if scheme=="dark" else "rgb(245, 244, 238)")
   page.locator("summary").click();assert page.locator("details").get_attribute("open") is not None
   assert all(url.startswith("file:") for url in requests),requests
   if width==1200 and scheme=="light" and a.screenshot:
    a.screenshot.parent.mkdir(parents=True,exist_ok=True);page.screenshot(path=str(a.screenshot),full_page=True)
   ctx.close();print(f"PASS: offline HTML {width}px {scheme}, 5 tables, 22 measurements, signed delta, details and no external resources")
  browser.close()
