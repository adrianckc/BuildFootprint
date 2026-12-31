# BuildFootprint：一次 build 前後，硬碟空間有咩變？

**v1.0.0 Stable（離線功能範圍）**，Windows x64 免安裝原生視窗及 CLI。佢唔係常駐監視器，亦唔會幫你清 cache。你做一次前後快照，就可以睇同一時段內，Windows 可用空間、指定 VHDX 檔案及已匯出嘅 Docker／Buildx 數據有咩分別。

## 開始使用

1. 解壓，雙擊 `Open BuildFootprint.cmd`，指定一個現有嘅私人資料夾做 workspace，填 profile ID、磁碟路徑。VHDX 同 Engine／Buildx 已有匯出係選填。可用 Save profile 保留設定，下次 Load profile。
2. **Start receipt**：擷取 baseline；如常做你自己嘅 build。程式唔會代你執行 build。
3. 如有新 Docker／Buildx 匯出，喺 Finish 前填入新檔案（程式會清空上一輪匯入路徑）。按 **Finish receipt**，喺 receipt 資料夾開 `receipt.html`。

History 可以列出你指定 workspace 嘅紀錄。有校驗檔不代表已驗證；按「驗證紀錄」先會以 SHA-256 檢查所選紀錄。重開程式後填 Receipt ID，按 Resume receipt 恢復原設定。程式不覆蓋舊檔，遇到中途寫入失敗會保留現有檔案。未封存舊 Preview baseline 不會自動遷移；請用原版完成或建立新 Stable 紀錄。舊 snapshot 仍可用 diff。

原生視窗支援繁中 / English、深色 / 淺色切換、鍵盤及縮放。用 buildfootprint.exe gui --lang zh-HK --theme dark --zoom 150 開啟。

免 Docker 示範：直接開壓縮檔入面嘅 `sample-report.html` 或 `sample-legacy-report.html`（全部合成資料，唔係真實 Docker）。

## 改善功能

- 支援舊 Engine API 格式、新 v1.52–1.57 typed usage 格式；image、container、volume、Engine cache 分開。Buildx 係你選定嘅 builder，shared/private 分開，唔可以將各層數字相加。Buildx JSON 亦可能係四捨五入嘅 SI 大小，會標示 approximate，唔會同精確 bytes 比較。
- 同一 scope、同一 volume、同一 VHD 檔案、同一 Engine 來源先可比較相應差值。API／storage backend 變更、缺少資料或來源衝突顯示 unknown/not comparable。
- `share.html`、`share.json` 移除路徑、本機識別碼、alias 同絕對時間，但仍有使用量及差值，分享前檢查。
- **唔會連真實 Docker、開 WSL、bootstrap builder、讀 VM 內容、掃全機或清空任何東西。** Live capture 不屬於 Stable 離線功能，刻意封鎖；官方 Desktop running 狀態唔代表 backend 一定唔會被喚醒。請自行提供由已開啟本地環境取得嘅匯出檔。

進階 CLI：
```powershell
.\buildfootprint.exe snapshot --disk C:\ --scope my-build --out before.json
# 自己做 build
.\buildfootprint.exe snapshot --disk C:\ --scope my-build --out after.json
.\buildfootprint.exe diff --before before.json --after after.json --format html --out receipt.html
```

Profile 同 snapshot 應保留喺私人資料夾，不是加密文件。新紀錄有兩份 SHA-256 校驗檔，可偵測意外修改或未完成輸出，但唔係簽署，有寫入權限的人可以重算。Windows 執行檔未簽署；未支援及未實測真實 Windows Docker Desktop / WSL Live Capture。Tagged v0.2.0 已喺獨立 GitHub Linux runner 實測本地 Engine API 1.47、1.52、1.54、CLI 同 Buildx 匯出；Stable CI 保留此驗收。Windows host 同稀疏檔案 metadata 有實測。所有測量係時段內觀察結果，**不能證明某個 build 消耗了多少空間，也不能估算清理後會得到多少實際磁碟空間。**

[英文說明](README.md) · [格式](docs/FORMATS.md) · [驗收](docs/VALIDATION.md) · [改善路線](docs/UPGRADE-ROADMAP.md) · MIT OR Apache-2.0
