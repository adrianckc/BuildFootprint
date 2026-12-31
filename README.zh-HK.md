# BuildFootprint：一次 build 前後，硬碟空間有咩變？

v0.1.0 Preview，Windows x64 免安裝 CLI。佢唔係另一個常駐資源監視器，亦唔會幫你清 cache。你做一次前後快照，就可以睇同一時段內，Windows 可用空間、指定 VHDX 檔案及已匯出嘅 Docker／Buildx 數據有咩分別。原始數字唔可以相加，亦唔證明變化係個 build 造成。

## 三步用法

1. 解壓後可先開 `sample-report.html`，睇合成數據示範，唔需要 Docker。
2. 喺解壓目錄開 PowerShell，打：

```powershell
.\buildfootprint.exe snapshot --disk C:\ --scope my-build --out before.json
# 如常做自己個 build，之後再打：
.\buildfootprint.exe snapshot --disk C:\ --scope my-build --out after.json
.\buildfootprint.exe diff --before before.json --after after.json --format html --out receipt.html
```

3. 自己開 `receipt.html`。Host 負數表示少咗可用空間。其他程式、Windows 更新或快照本身亦可能影響呢個數。冇提供證據嘅欄會係 unknown，唔係零。用新檔名，程式唔會覆蓋舊檔。

## 想拆開睇邊一層變咗

- **VHDX：**兩次 snapshot 都加 `--vhd "D:\VMs\example.vhdx"`，同時指定 `--disk D:\`。只讀檔案 metadata，不掛載、唔開 WSL、唔掃描 VM。檔案長度、檔案系統實際分配量、guest 容量係三樣嘢。
- **Engine：**加 `--engine-json images.jsonl --engine-id workstation-engine`，讀已經匯出嘅本地 Docker 報告。CLI 顯示嘅大小通常經過四捨五入，會同 API 精確 bytes 分開。多個 image 可以共用 layer，唔會夾硬將 shared size 相加。
- **Buildx：**加 `--buildx-json builder.jsonl --builder-id local-builder`。private / shared 記錄分開顯示，唔可以將兩者同 host 或 image 相加估算可釋放空間。
- **限制：**程式唔會自動連 Docker；要由你揀同一個已運行本地 engine／builder 嘅現成匯出。無法核實匯出時間同真實來源。換咗 VHD 檔或 builder，相關差值會顯示 unknown。HTML 唔會上傳，但 scope、時間、容量仍可能敏感；分享前先檢查。

[英文說明](README.md) · [資料格式及範例](docs/FORMATS.md) · [驗收實錄及未測範圍](docs/VALIDATION.md)。Preview 未做程式碼簽署。MIT 或 Apache-2.0 雙授權。
